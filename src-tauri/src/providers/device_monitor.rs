use std::collections::BTreeMap;

use serde_json::Value;

use crate::error::AppError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SensorKind {
    Temperature,
    Fan,
    PowerSupply,
}

impl SensorKind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Temperature => "temperature",
            Self::Fan => "fan",
            Self::PowerSupply => "power_supply",
        }
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct DeviceSensorObservation {
    pub(crate) kind: SensorKind,
    pub(crate) name: String,
    pub(crate) status: String,
    pub(crate) current_value: Option<f64>,
    pub(crate) unit: Option<String>,
    pub(crate) warning_threshold: Option<f64>,
    pub(crate) critical_threshold: Option<f64>,
    pub(crate) details: serde_json::Value,
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct DeviceObservation {
    pub(crate) cpu_percent: Option<f64>,
    pub(crate) memory_percent: Option<f64>,
    pub(crate) memory_used_bytes: Option<i64>,
    pub(crate) memory_available_bytes: Option<i64>,
    pub(crate) uptime_seconds: Option<i64>,
    pub(crate) sensors: Vec<DeviceSensorObservation>,
    pub(crate) unavailable_metrics: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DeviceCommand {
    pub(crate) metric: &'static str,
    pub(crate) command: &'static str,
}

pub(crate) fn commands(provider_id: &str) -> Result<&'static [DeviceCommand], AppError> {
    match provider_id {
        "arista-eos" => Ok(&[
            DeviceCommand {
                metric: "environment",
                command: "show environment all | json",
            },
            DeviceCommand {
                metric: "cpu",
                command: "show processes top once | json",
            },
            DeviceCommand {
                metric: "system",
                command: "show version | json",
            },
        ]),
        "cisco-ios" => Ok(&[
            DeviceCommand {
                metric: "environment",
                command: "show environment all",
            },
            DeviceCommand {
                metric: "cpu",
                command: "show processes cpu | include CPU utilization",
            },
            DeviceCommand {
                metric: "memory",
                command: "show processes memory | include Processor Pool",
            },
            DeviceCommand {
                metric: "system",
                command: "show version | include uptime",
            },
        ]),
        _ => Err(AppError::Validation(
            "Unsupported device-health provider; select Arista EOS or Cisco IOS/IOS-XE".into(),
        )),
    }
}

pub(crate) fn parse(
    provider_id: &str,
    outputs: &BTreeMap<String, String>,
) -> Result<DeviceObservation, AppError> {
    match provider_id {
        "arista-eos" => parse_arista(outputs),
        "cisco-ios" => Ok(parse_cisco(outputs)),
        _ => Err(AppError::Validation(
            "Unsupported device-health provider; select Arista EOS or Cisco IOS/IOS-XE".into(),
        )),
    }
}

fn parse_arista(outputs: &BTreeMap<String, String>) -> Result<DeviceObservation, AppError> {
    let mut observation = DeviceObservation::default();
    if let Some(raw) = outputs.get("environment") {
        let root: Value = serde_json::from_str(raw).map_err(|error| {
            AppError::Validation(format!("Invalid Arista EOS environment JSON: {error}"))
        })?;
        parse_arista_sensor_group(
            &root,
            &["tempSensors", "temperatureSensors"],
            SensorKind::Temperature,
            &mut observation.sensors,
        );
        parse_arista_sensor_group(
            &root,
            &["fans", "fanTraySlots"],
            SensorKind::Fan,
            &mut observation.sensors,
        );
        parse_arista_sensor_group(
            &root,
            &["powerSupplies", "powerSupplySlots"],
            SensorKind::PowerSupply,
            &mut observation.sensors,
        );
    } else {
        observation.unavailable_metrics.push("environment".into());
    }
    if let Some(raw) = outputs.get("cpu") {
        let root: Value = serde_json::from_str(raw).map_err(|error| {
            AppError::Validation(format!("Invalid Arista EOS CPU JSON: {error}"))
        })?;
        observation.cpu_percent = find_number(&root, &["cpuUtilization", "cpuPercentage", "cpu"]);
        if observation.cpu_percent.is_none() {
            observation.unavailable_metrics.push("cpu".into());
        }
    } else {
        observation.unavailable_metrics.push("cpu".into());
    }
    if let Some(raw) = outputs.get("system") {
        let root: Value = serde_json::from_str(raw).map_err(|error| {
            AppError::Validation(format!("Invalid Arista EOS system JSON: {error}"))
        })?;
        observation.uptime_seconds = find_i64(&root, &["uptime", "upTime"]);
        let total = find_i64(&root, &["memTotal", "memoryTotal"]);
        let free = find_i64(&root, &["memFree", "memoryFree"]);
        if let (Some(total), Some(free)) = (total, free) {
            let multiplier = if total < 1_000_000_000 { 1024 } else { 1 };
            let total = total.saturating_mul(multiplier);
            let free = free.saturating_mul(multiplier);
            observation.memory_available_bytes = Some(free);
            observation.memory_used_bytes = Some(total.saturating_sub(free));
            if total > 0 {
                observation.memory_percent =
                    Some((total.saturating_sub(free)) as f64 * 100.0 / total as f64);
            }
        } else {
            observation.unavailable_metrics.push("memory".into());
        }
        if observation.uptime_seconds.is_none() {
            observation.unavailable_metrics.push("uptime".into());
        }
    } else {
        observation
            .unavailable_metrics
            .extend(["memory".into(), "uptime".into()]);
    }
    observation.sensors.sort_by(|left, right| {
        left.kind
            .as_str()
            .cmp(right.kind.as_str())
            .then(left.name.cmp(&right.name))
    });
    observation.unavailable_metrics.sort();
    observation.unavailable_metrics.dedup();
    Ok(observation)
}

fn parse_arista_sensor_group(
    root: &Value,
    keys: &[&str],
    kind: SensorKind,
    destination: &mut Vec<DeviceSensorObservation>,
) {
    let Some(group) = find_object(root, keys) else {
        return;
    };
    for (name, value) in group {
        let raw_status = find_string(value, &["status", "state", "condition"]);
        let current_value = match kind {
            SensorKind::Temperature => {
                find_number(value, &["currentTemperature", "temperature", "value"])
            }
            SensorKind::Fan => find_number(value, &["speed", "rpm", "actualSpeed"]),
            SensorKind::PowerSupply => None,
        };
        destination.push(DeviceSensorObservation {
            kind,
            name: name.clone(),
            status: normalize_status(raw_status.as_deref()),
            current_value,
            unit: match kind {
                SensorKind::Temperature if current_value.is_some() => Some("celsius".into()),
                SensorKind::Fan if current_value.is_some() => Some("rpm".into()),
                _ => None,
            },
            warning_threshold: find_number(
                value,
                &["overheatThreshold", "warningThreshold", "highWarning"],
            ),
            critical_threshold: find_number(
                value,
                &["criticalThreshold", "highCritical", "shutdownThreshold"],
            ),
            details: value.clone(),
        });
    }
}

fn parse_cisco(outputs: &BTreeMap<String, String>) -> DeviceObservation {
    let mut observation = DeviceObservation::default();
    if let Some(raw) = outputs.get("environment") {
        for line in raw.lines().map(str::trim).filter(|line| !line.is_empty()) {
            let upper = line.to_ascii_uppercase();
            let kind = if upper.contains("TEMPERATURE") || upper.starts_with("TEMP") {
                Some(SensorKind::Temperature)
            } else if upper.contains("FAN") {
                Some(SensorKind::Fan)
            } else if upper.contains("POWER") || upper.contains("PSU") {
                Some(SensorKind::PowerSupply)
            } else {
                None
            };
            let Some(kind) = kind else {
                continue;
            };
            let current_value = if kind == SensorKind::Temperature {
                first_number(line)
            } else if kind == SensorKind::Fan {
                number_before_label(line, "RPM")
            } else {
                None
            };
            observation.sensors.push(DeviceSensorObservation {
                kind,
                name: line
                    .split([':', ','])
                    .next()
                    .unwrap_or(line)
                    .trim()
                    .to_string(),
                status: normalize_status(Some(line)),
                current_value,
                unit: match kind {
                    SensorKind::Temperature if current_value.is_some() => Some("celsius".into()),
                    SensorKind::Fan if current_value.is_some() => Some("rpm".into()),
                    _ => None,
                },
                warning_threshold: number_after_label(line, "warning"),
                critical_threshold: number_after_label(line, "critical"),
                details: serde_json::json!({ "raw": line }),
            });
        }
        if observation.sensors.is_empty() {
            observation.unavailable_metrics.push("environment".into());
        }
    } else {
        observation.unavailable_metrics.push("environment".into());
    }
    observation.cpu_percent = outputs
        .get("cpu")
        .and_then(|raw| number_after_label(raw, "five seconds:").or_else(|| first_percent(raw)));
    if observation.cpu_percent.is_none() {
        observation.unavailable_metrics.push("cpu".into());
    }
    if let Some(raw) = outputs.get("memory") {
        let total = integer_after_label(raw, "Total:");
        let used = integer_after_label(raw, "Used:");
        let free = integer_after_label(raw, "Free:");
        observation.memory_used_bytes = used;
        observation.memory_available_bytes = free;
        if let (Some(total), Some(used)) = (total, used) {
            if total > 0 {
                observation.memory_percent = Some(used as f64 * 100.0 / total as f64);
            }
        }
    }
    if observation.memory_percent.is_none() {
        observation.unavailable_metrics.push("memory".into());
    }
    observation.uptime_seconds = outputs
        .get("system")
        .and_then(|raw| parse_cisco_uptime(raw));
    if observation.uptime_seconds.is_none() {
        observation.unavailable_metrics.push("uptime".into());
    }
    observation.sensors.sort_by(|left, right| {
        left.kind
            .as_str()
            .cmp(right.kind.as_str())
            .then(left.name.cmp(&right.name))
    });
    observation.unavailable_metrics.sort();
    observation.unavailable_metrics.dedup();
    observation
}

fn find_object<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a serde_json::Map<String, Value>> {
    if let Some(object) = value.as_object() {
        for key in keys {
            if let Some(found) = object.get(*key).and_then(Value::as_object) {
                return Some(found);
            }
        }
        for child in object.values() {
            if let Some(found) = find_object(child, keys) {
                return Some(found);
            }
        }
    }
    None
}

fn find_number(value: &Value, keys: &[&str]) -> Option<f64> {
    if let Some(object) = value.as_object() {
        for key in keys {
            if let Some(found) = object.get(*key).and_then(Value::as_f64) {
                return Some(found);
            }
        }
        for child in object.values() {
            if let Some(found) = find_number(child, keys) {
                return Some(found);
            }
        }
    }
    None
}

fn find_i64(value: &Value, keys: &[&str]) -> Option<i64> {
    find_number(value, keys).and_then(|number| {
        if number.is_finite() && number >= 0.0 && number <= i64::MAX as f64 {
            Some(number as i64)
        } else {
            None
        }
    })
}

fn find_string(value: &Value, keys: &[&str]) -> Option<String> {
    let object = value.as_object()?;
    keys.iter()
        .find_map(|key| object.get(*key)?.as_str().map(str::to_string))
}

fn normalize_status(raw: Option<&str>) -> String {
    let raw = raw.unwrap_or_default().to_ascii_lowercase();
    if [
        "critical", "failed", "failure", "fault", "not ok", "shutdown",
    ]
    .iter()
    .any(|value| raw.contains(value))
    {
        "critical".into()
    } else if ["warning", "degraded", "minor"]
        .iter()
        .any(|value| raw.contains(value))
    {
        "warning".into()
    } else if ["ok", "good", "normal", "healthy", "operational", "on"]
        .iter()
        .any(|value| raw.contains(value))
    {
        "healthy".into()
    } else {
        "unknown".into()
    }
}

fn first_number(raw: &str) -> Option<f64> {
    raw.split(|character: char| !(character.is_ascii_digit() || character == '.'))
        .find(|part| !part.is_empty())?
        .parse()
        .ok()
}

fn first_percent(raw: &str) -> Option<f64> {
    let before = raw.split('%').next()?;
    before
        .split(|character: char| !(character.is_ascii_digit() || character == '.'))
        .rfind(|part| !part.is_empty())?
        .parse()
        .ok()
}

fn number_after_label(raw: &str, label: &str) -> Option<f64> {
    let index = raw.to_ascii_lowercase().find(&label.to_ascii_lowercase())?;
    first_number(&raw[index + label.len()..])
}

fn integer_after_label(raw: &str, label: &str) -> Option<i64> {
    number_after_label(raw, label).map(|number| number as i64)
}

fn number_before_label(raw: &str, label: &str) -> Option<f64> {
    let index = raw.to_ascii_uppercase().find(&label.to_ascii_uppercase())?;
    raw[..index]
        .split(|character: char| !(character.is_ascii_digit() || character == '.'))
        .rfind(|part| !part.is_empty())?
        .parse()
        .ok()
}

fn parse_cisco_uptime(raw: &str) -> Option<i64> {
    let lower = raw.to_ascii_lowercase();
    let suffix = lower.split_once("uptime is")?.1;
    let mut seconds = 0_i64;
    let tokens = suffix
        .split(|character: char| character == ',' || character.is_whitespace())
        .filter(|token| !token.is_empty())
        .collect::<Vec<_>>();
    for pair in tokens.windows(2) {
        let Ok(value) = pair[0].parse::<i64>() else {
            continue;
        };
        let multiplier = if pair[1].starts_with("year") {
            31_536_000
        } else if pair[1].starts_with("week") {
            604_800
        } else if pair[1].starts_with("day") {
            86_400
        } else if pair[1].starts_with("hour") {
            3_600
        } else if pair[1].starts_with("minute") {
            60
        } else {
            0
        };
        seconds = seconds.saturating_add(value.saturating_mul(multiplier));
    }
    (seconds > 0).then_some(seconds)
}

#[cfg(test)]
mod tests {
    use super::{commands, parse, SensorKind};
    use std::collections::BTreeMap;

    #[test]
    fn declares_only_read_only_vendor_commands() {
        let arista = commands("arista-eos").unwrap();
        let cisco = commands("cisco-ios").unwrap();
        assert!(arista
            .iter()
            .chain(cisco)
            .all(|command| command.command.starts_with("show ")));
        assert!(commands("generic-ssh").is_err());
    }

    #[test]
    fn parses_arista_environment_resources_and_uptime() {
        let outputs = BTreeMap::from([
            ("environment".into(), r#"{"tempSensors":{"Inlet":{"status":"ok","currentTemperature":34.5,"overheatThreshold":70,"criticalThreshold":85}},"fans":{"Fan1":{"status":"ok","speed":7200}},"powerSupplies":{"PSU1":{"status":"failed"}}}"#.into()),
            ("cpu".into(), r#"{"cpuInfo":{"cpuUtilization":18.5}}"#.into()),
            ("system".into(), r#"{"uptime":86400,"memTotal":1000,"memFree":250}"#.into()),
        ]);
        let observation = parse("arista-eos", &outputs).unwrap();
        assert_eq!(observation.cpu_percent, Some(18.5));
        assert_eq!(observation.memory_percent, Some(75.0));
        assert_eq!(observation.uptime_seconds, Some(86_400));
        assert_eq!(observation.sensors.len(), 3);
        assert_eq!(observation.sensors[0].kind, SensorKind::Fan);
        assert!(observation
            .sensors
            .iter()
            .any(|sensor| sensor.name == "PSU1" && sensor.status == "critical"));
    }

    #[test]
    fn parses_cisco_text_and_marks_missing_metrics_unavailable() {
        let outputs = BTreeMap::from([
            ("environment".into(), "TEMPERATURE: Inlet 42 C, status OK, warning 70, critical 85\nFAN: Fan 1, status OK, 8100 RPM\nPOWER: PSU 1, status OK".into()),
            ("cpu".into(), "CPU utilization for five seconds: 12%/1%; one minute: 8%".into()),
            ("memory".into(), "Processor Pool Total: 1000 Used: 400 Free: 600".into()),
            ("system".into(), "Switch uptime is 12 days, 3 hours, 4 minutes".into()),
        ]);
        let observation = parse("cisco-ios", &outputs).unwrap();
        assert_eq!(observation.cpu_percent, Some(12.0));
        assert_eq!(observation.memory_percent, Some(40.0));
        assert_eq!(observation.uptime_seconds, Some(1_047_840));
        assert_eq!(observation.sensors.len(), 3);
        assert!(observation.unavailable_metrics.is_empty());

        let partial = parse(
            "cisco-ios",
            &BTreeMap::from([("system".into(), "unsupported".into())]),
        )
        .unwrap();
        assert_eq!(
            partial.unavailable_metrics,
            vec!["cpu", "environment", "memory", "uptime"]
        );
    }
}
