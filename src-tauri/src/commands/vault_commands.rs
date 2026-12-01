use std::sync::atomic::AtomicBool;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};
use zeroize::Zeroize;

use super::diagnostics::execute_bounded_ssh_command;
use crate::credential_vault::{self, CredentialVault};
use crate::db::Database;
use crate::error::AppError;
use crate::terminal::{authenticated_ssh_session, NativeSshManager};

const VAULT_PREFIX: &str = "$(vault ";
const MAX_TEMPLATE_CHARS: usize = 8_192;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VaultField {
    Username,
    Password,
}

#[derive(Debug, PartialEq, Eq)]
struct VaultReference {
    start: usize,
    end: usize,
    credential_name: String,
    field: VaultField,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultCommandInspection {
    reference_count: usize,
    uses_password: bool,
}

struct ResolvedVaultCommand {
    command: String,
    secrets: Vec<String>,
}

impl Drop for ResolvedVaultCommand {
    fn drop(&mut self) {
        self.command.zeroize();
        for secret in &mut self.secrets {
            secret.zeroize();
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecuteVaultCommandRequest {
    tab_id: String,
    template: String,
    acknowledge_remote_argument_exposure: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultCommandResult {
    status: &'static str,
    exit_code: Option<i32>,
    truncated: bool,
    error: Option<String>,
}

fn validate_template(template: &str) -> Result<&str, AppError> {
    let template = template.trim();
    if template.is_empty() {
        return Err(AppError::Validation("Secure command is required".into()));
    }
    if template.chars().count() > MAX_TEMPLATE_CHARS {
        return Err(AppError::Validation(format!(
            "Secure command must not exceed {MAX_TEMPLATE_CHARS} characters"
        )));
    }
    if template
        .chars()
        .any(|character| character == '\0' || character == '\r' || character == '\n')
    {
        return Err(AppError::Validation(
            "Secure commands accept one command without line breaks".into(),
        ));
    }
    Ok(template)
}

fn parse_field(value: &str) -> Result<VaultField, AppError> {
    match value {
        "username" => Ok(VaultField::Username),
        "password" => Ok(VaultField::Password),
        _ => Err(AppError::Validation(
            "Vault references support only username or password fields".into(),
        )),
    }
}

fn parse_references(template: &str) -> Result<Vec<VaultReference>, AppError> {
    let template = validate_template(template)?;
    let mut references = Vec::new();
    let mut cursor = 0;

    while let Some(start) = find_next_reference(template, cursor)? {
        let content_start = start + VAULT_PREFIX.len();
        let (credential_name, field_start) = if template.as_bytes().get(content_start)
            == Some(&b'"')
        {
            let mut escaped = false;
            let mut closing_quote = None;
            for (offset, byte) in template.as_bytes()[content_start + 1..].iter().enumerate() {
                if escaped {
                    escaped = false;
                } else if *byte == b'\\' {
                    escaped = true;
                } else if *byte == b'"' {
                    closing_quote = Some(content_start + 1 + offset);
                    break;
                }
            }
            let closing_quote = closing_quote.ok_or_else(|| {
                AppError::Validation("Vault credential name has an unterminated quote".into())
            })?;
            let name: String = serde_json::from_str(&template[content_start..=closing_quote])
                .map_err(|_| AppError::Validation("Vault credential name is invalid".into()))?;
            if template.as_bytes().get(closing_quote + 1) != Some(&b'.') {
                return Err(AppError::Validation(
                    "Quoted vault credential names must be followed by .username or .password"
                        .into(),
                ));
            }
            (name, closing_quote + 2)
        } else {
            let closing = template[content_start..]
                .find(')')
                .map(|offset| content_start + offset)
                .ok_or_else(|| AppError::Validation("Vault reference is missing ')'".into()))?;
            let body = &template[content_start..closing];
            let (name, _) = body.rsplit_once('.').ok_or_else(|| {
                AppError::Validation(
                    "Vault reference must use credential_name.username or credential_name.password"
                        .into(),
                )
            })?;
            if name.is_empty()
                || !name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
            {
                return Err(AppError::Validation(
                    "Use letters, numbers, '-' or '_' in unquoted credential names; quote other names"
                        .into(),
                ));
            }
            (name.to_string(), content_start + name.len() + 1)
        };

        if credential_name.is_empty() || credential_name.chars().count() > 120 {
            return Err(AppError::Validation(
                "Vault credential name is empty or too long".into(),
            ));
        }
        let closing = template[field_start..]
            .find(')')
            .map(|offset| field_start + offset)
            .ok_or_else(|| AppError::Validation("Vault reference is missing ')'".into()))?;
        let field = parse_field(&template[field_start..closing])?;
        references.push(VaultReference {
            start,
            end: closing + 1,
            credential_name,
            field,
        });
        cursor = closing + 1;
    }

    if references.is_empty() {
        return Err(AppError::Validation(
            "Secure command must contain at least one $(vault credential.field) reference".into(),
        ));
    }
    Ok(references)
}

fn find_next_reference(template: &str, cursor: usize) -> Result<Option<usize>, AppError> {
    let bytes = template.as_bytes();
    let mut index = cursor;
    let mut quote = None;
    while index < bytes.len() {
        match (quote, bytes[index]) {
            (Some(b'\''), b'\'') | (Some(b'"'), b'"') => {
                quote = None;
                index += 1;
            }
            (Some(b'\''), _) => index += 1,
            (Some(b'"'), b'\\') => index = (index + 2).min(bytes.len()),
            (Some(b'"'), _) if template[index..].starts_with(VAULT_PREFIX) => {
                return Err(AppError::Validation(
                    "Vault references must not be placed inside double quotes; SessionDock quotes resolved values safely"
                        .into(),
                ));
            }
            (Some(b'"'), _) => index += 1,
            (None, b'\\') => index = (index + 2).min(bytes.len()),
            (None, b'\'' | b'"') => {
                quote = Some(bytes[index]);
                index += 1;
            }
            (None, _) if template[index..].starts_with(VAULT_PREFIX) => {
                return Ok(Some(index));
            }
            (None, _) => index += 1,
            _ => unreachable!(),
        }
    }
    Ok(None)
}

fn push_shell_quoted(destination: &mut String, value: &str) {
    destination.push('\'');
    for character in value.chars() {
        if character == '\'' {
            destination.push_str("'\"'\"'");
        } else {
            destination.push(character);
        }
    }
    destination.push('\'');
}

fn resolve_command<F>(template: &str, mut resolve: F) -> Result<ResolvedVaultCommand, AppError>
where
    F: FnMut(&str, VaultField) -> Result<String, AppError>,
{
    let template = validate_template(template)?;
    let references = parse_references(template)?;
    let mut resolved = ResolvedVaultCommand {
        command: String::with_capacity(template.len()),
        secrets: Vec::new(),
    };
    let mut cursor = 0;

    for reference in references {
        resolved
            .command
            .push_str(&template[cursor..reference.start]);
        let value = resolve(&reference.credential_name, reference.field)?;
        push_shell_quoted(&mut resolved.command, &value);
        if reference.field == VaultField::Password {
            resolved.secrets.push(value);
        }
        cursor = reference.end;
    }
    resolved.command.push_str(&template[cursor..]);
    Ok(resolved)
}

#[tauri::command]
pub fn inspect_vault_command(template: String) -> Result<VaultCommandInspection, AppError> {
    let references = parse_references(&template)?;
    Ok(VaultCommandInspection {
        reference_count: references.len(),
        uses_password: references
            .iter()
            .any(|reference| reference.field == VaultField::Password),
    })
}

fn validate_tab_id(tab_id: &str) -> Result<(), AppError> {
    if tab_id.is_empty()
        || tab_id.len() > 128
        || !tab_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    {
        return Err(AppError::Validation(
            "Invalid terminal connection ID".into(),
        ));
    }
    Ok(())
}

fn credential_metadata(db: &Database, name: &str) -> Result<(String, String), AppError> {
    let conn = db.conn();
    let mut statement = conn.prepare(
        "SELECT username, vault_reference FROM credential_profiles WHERE name = ?1 LIMIT 2",
    )?;
    let mut rows = statement.query(rusqlite::params![name])?;
    let first = match rows.next()? {
        Some(row) => (row.get::<_, String>(0)?, row.get::<_, String>(1)?),
        None => {
            return Err(AppError::NotFound(format!(
                "Credential profile '{name}' was not found"
            )))
        }
    };
    if rows.next()?.is_some() {
        return Err(AppError::Validation(format!(
            "Credential name '{name}' is ambiguous; rename duplicate profiles"
        )));
    }
    Ok(first)
}

fn redact_secrets(output: &mut String, secrets: &[String]) {
    for secret in secrets.iter().filter(|secret| !secret.is_empty()) {
        if output.contains(secret) {
            let redacted = output.replace(secret, "[REDACTED]");
            output.zeroize();
            *output = redacted;
        }
    }
}

fn prepare_terminal_output(output: &mut String, secrets: &[String]) {
    redact_secrets(output, secrets);
    if !output.contains('\n') {
        return;
    }

    let mut formatted = String::with_capacity(output.len());
    for line in output.split_inclusive('\n') {
        match line.strip_suffix('\n') {
            Some(text) if !text.ends_with('\r') => {
                formatted.push_str(text);
                formatted.push_str("\r\n");
            }
            _ => formatted.push_str(line),
        }
    }
    output.zeroize();
    *output = formatted;
}

#[tauri::command]
pub async fn execute_vault_command(
    app: AppHandle,
    db: State<'_, Database>,
    ssh_manager: State<'_, NativeSshManager>,
    request: ExecuteVaultCommandRequest,
) -> Result<VaultCommandResult, AppError> {
    validate_tab_id(&request.tab_id)?;
    let inspection = inspect_vault_command(request.template.clone())?;
    if inspection.uses_password && !request.acknowledge_remote_argument_exposure {
        return Err(AppError::Validation(
            "Password references require confirmation of remote process-argument exposure".into(),
        ));
    }

    let vault = credential_vault::get_vault();
    let resolved = resolve_command(&request.template, |name, field| {
        let (username, vault_reference) = credential_metadata(&db, name)?;
        match field {
            VaultField::Username if username.is_empty() => Err(AppError::CredentialVault(format!(
                "Credential profile '{name}' has no saved username"
            ))),
            VaultField::Username => Ok(username),
            VaultField::Password => vault
                .get_secret(&vault_reference)?
                .filter(|password| !password.is_empty())
                .ok_or_else(|| {
                    AppError::CredentialVault(format!(
                        "Credential profile '{name}' has no saved password"
                    ))
                }),
        }
    })?;

    let session = authenticated_ssh_session(&ssh_manager, &request.tab_id).await?;
    let cancelled = AtomicBool::new(false);
    let mut output = execute_bounded_ssh_command(&session, &resolved.command, &cancelled).await;
    prepare_terminal_output(&mut output.stdout, &resolved.secrets);
    prepare_terminal_output(&mut output.stderr, &resolved.secrets);
    drop(resolved);

    let event_name = format!("terminal-data-{}", request.tab_id);
    let emit_result = (|| {
        if !output.stdout.is_empty() {
            app.emit(&event_name, &output.stdout).map_err(|error| {
                AppError::Generic(format!("Secure command output failed: {error}"))
            })?;
        }
        if !output.stderr.is_empty() {
            app.emit(&event_name, &output.stderr).map_err(|error| {
                AppError::Generic(format!("Secure command output failed: {error}"))
            })?;
        }
        Ok::<(), AppError>(())
    })();

    let result = VaultCommandResult {
        status: output.status,
        exit_code: output.exit_code,
        truncated: output.truncated,
        error: output.error,
    };
    output.stdout.zeroize();
    output.stderr.zeroize();
    emit_result?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::{inspect_vault_command, prepare_terminal_output, resolve_command, VaultField};
    use crate::error::AppError;

    #[test]
    fn inspects_username_and_password_references() {
        let inspection = inspect_vault_command(
            "ipmitool -U $(vault hls3.username) -P $(vault hls3.password) fru".into(),
        )
        .unwrap();
        assert_eq!(inspection.reference_count, 2);
        assert!(inspection.uses_password);
    }

    #[test]
    fn resolves_quoted_names_and_shell_quotes_metacharacters() {
        let resolved = resolve_command(
            "tool --user=$(vault \"Data Center's Admin\".username) --password $(vault profile.password)",
            |name, field| match (name, field) {
                ("Data Center's Admin", VaultField::Username) => Ok("ops user".into()),
                ("profile", VaultField::Password) => Ok("p@ss'; reboot".into()),
                _ => Err(AppError::NotFound("Credential reference not found".into())),
            },
        )
        .unwrap();

        assert_eq!(
            resolved.command,
            "tool --user='ops user' --password 'p@ss'\"'\"'; reboot'"
        );
        assert_eq!(resolved.secrets, vec!["p@ss'; reboot"]);
    }

    #[test]
    fn rejects_missing_credentials_invalid_fields_and_partial_syntax() {
        assert!(resolve_command("tool $(vault missing.password)", |_, _| {
            Err(AppError::NotFound("Credential reference not found".into()))
        })
        .is_err());
        assert!(inspect_vault_command("tool $(vault profile.token)".into()).is_err());
        assert!(inspect_vault_command("tool $(vault bad name.password)".into()).is_err());
        assert!(inspect_vault_command("tool $(vault profile.password".into()).is_err());
    }

    #[test]
    fn distinguishes_literal_and_ambiguous_shell_contexts() {
        let resolved = resolve_command(
            r#"printf '%s' '$(vault literal.password)' \$(vault escaped.password); tool $(vault active.username)"#,
            |name, field| match (name, field) {
                ("active", VaultField::Username) => Ok("operator".into()),
                _ => Err(AppError::NotFound("Unexpected literal reference".into())),
            },
        )
        .unwrap();
        assert_eq!(
            resolved.command,
            r#"printf '%s' '$(vault literal.password)' \$(vault escaped.password); tool 'operator'"#
        );
        assert!(inspect_vault_command(r#"tool "$(vault active.username)""#.into()).is_err());
        assert!(
            inspect_vault_command("echo $(date); tool $(vault active.username)".into()).is_ok()
        );
    }

    #[test]
    fn redacts_every_resolved_password_from_remote_output() {
        let mut output = "password=secret and secret again".to_string();
        prepare_terminal_output(&mut output, &["secret".into()]);
        assert_eq!(output, "password=[REDACTED] and [REDACTED] again");
    }

    #[test]
    fn converts_bare_line_feeds_for_terminal_display_after_redaction() {
        let mut output =
            "\x1b[32mDevice\x1b[0m\n\n  Board: test\r\n50%\r100%\nkey=sample\nsecret".to_string();
        prepare_terminal_output(&mut output, &["sample\nsecret".into()]);
        assert_eq!(
            output,
            "\x1b[32mDevice\x1b[0m\r\n\r\n  Board: test\r\n50%\r100%\r\nkey=[REDACTED]"
        );
    }
}
