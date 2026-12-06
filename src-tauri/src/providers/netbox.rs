use std::net::IpAddr;

use reqwest::Url;
use serde::Deserialize;
use serde_json::Value;

use crate::error::AppError;

use super::inventory::InventoryDevice;

pub(crate) const PROVIDER_ID: &str = "netbox";

#[derive(Debug, PartialEq)]
pub(crate) struct NetBoxDevicePage {
    pub total: u64,
    pub devices: Vec<InventoryDevice>,
    pub truncated: bool,
}

#[derive(Deserialize)]
struct NetBoxResponse {
    count: u64,
    next: Option<String>,
    results: Vec<NetBoxDevice>,
}

#[derive(Deserialize)]
struct NetBoxDevice {
    id: u64,
    name: String,
    #[serde(default)]
    status: Value,
    #[serde(default)]
    role: Value,
    #[serde(default)]
    device_type: Value,
    #[serde(default)]
    site: Value,
    #[serde(default)]
    location: Value,
    #[serde(default)]
    rack: Value,
    position: Option<f64>,
    serial: Option<String>,
    #[serde(default)]
    primary_ip4: Value,
    #[serde(default)]
    primary_ip6: Value,
    #[serde(default)]
    tags: Vec<Value>,
}

pub(crate) fn normalize_base_url(value: &str) -> Result<String, AppError> {
    let mut url = Url::parse(value.trim())
        .map_err(|_| AppError::Validation("NetBox URL is invalid".into()))?;
    if url.scheme() != "https" || url.host_str().is_none() {
        return Err(AppError::Validation(
            "NetBox URL must use HTTPS and include a host".into(),
        ));
    }
    if !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(AppError::Validation(
            "NetBox URL cannot contain credentials, a query, or a fragment".into(),
        ));
    }
    if !url.path().ends_with('/') {
        let path = format!("{}/", url.path());
        url.set_path(&path);
    }
    Ok(url.to_string())
}

pub(crate) fn devices_endpoint(
    base_url: &str,
    query: Option<&str>,
    limit: usize,
) -> Result<Url, AppError> {
    let base = Url::parse(base_url)
        .map_err(|_| AppError::Validation("Stored NetBox URL is invalid".into()))?;
    let mut endpoint = base
        .join("api/dcim/devices/")
        .map_err(|_| AppError::Validation("NetBox device endpoint is invalid".into()))?;
    {
        let mut pairs = endpoint.query_pairs_mut();
        pairs.append_pair("limit", &limit.to_string());
        if let Some(query) = query.map(str::trim).filter(|query| !query.is_empty()) {
            pairs.append_pair("q", query);
        }
    }
    Ok(endpoint)
}

pub(crate) fn status_endpoint(base_url: &str) -> Result<Url, AppError> {
    Url::parse(base_url)
        .map_err(|_| AppError::Validation("Stored NetBox URL is invalid".into()))?
        .join("api/status/")
        .map_err(|_| AppError::Validation("NetBox status endpoint is invalid".into()))
}

pub(crate) fn parse_devices(
    bytes: &[u8],
    requested_limit: usize,
) -> Result<NetBoxDevicePage, AppError> {
    let response: NetBoxResponse = serde_json::from_slice(bytes)
        .map_err(|_| AppError::Validation("NetBox returned invalid device data".into()))?;
    let devices = response
        .results
        .into_iter()
        .map(normalize_device)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(NetBoxDevicePage {
        total: response.count,
        truncated: response.next.is_some() || response.count > requested_limit as u64,
        devices,
    })
}

fn normalize_device(device: NetBoxDevice) -> Result<InventoryDevice, AppError> {
    let name = device.name.trim();
    if name.is_empty() || name.chars().count() > 255 {
        return Err(AppError::Validation(
            "NetBox returned a device with an invalid name".into(),
        ));
    }
    let device_type = nested_text(&device.device_type, &["display", "model", "name"]);
    let vendor = device
        .device_type
        .get("manufacturer")
        .and_then(|value| nested_text(value, &["display", "name"]));
    let tags = device
        .tags
        .iter()
        .filter_map(|tag| {
            nested_text(tag, &["name", "display"]).or_else(|| tag.as_str().and_then(clean_text))
        })
        .collect();

    Ok(InventoryDevice {
        provider_id: PROVIDER_ID,
        external_id: device.id.to_string(),
        name: name.to_string(),
        host: ip_address(&device.primary_ip4).or_else(|| ip_address(&device.primary_ip6)),
        status: nested_text(&device.status, &["label", "value"]),
        role: nested_text(&device.role, &["display", "name"]),
        device_type,
        vendor,
        model: nested_text(&device.device_type, &["model", "display", "name"]),
        serial: device.serial.as_deref().and_then(clean_text),
        site: nested_text(&device.site, &["display", "name"]),
        location: nested_text(&device.location, &["display", "name"]),
        rack: nested_text(&device.rack, &["display", "name"]),
        rack_position: device.position,
        tags,
    })
}

fn nested_text(value: &Value, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|key| value.get(*key).and_then(Value::as_str).and_then(clean_text))
        .or_else(|| value.as_str().and_then(clean_text))
}

fn clean_text(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty() && trimmed.chars().count() <= 512).then(|| trimmed.to_string())
}

fn ip_address(value: &Value) -> Option<String> {
    let address = value.get("address")?.as_str()?;
    let host = address.split('/').next()?.trim();
    host.parse::<IpAddr>()
        .ok()
        .map(|address| address.to_string())
}

#[cfg(test)]
mod tests {
    use super::{devices_endpoint, normalize_base_url, parse_devices, status_endpoint};

    #[test]
    fn validates_https_base_urls_and_builds_encoded_read_only_endpoint() {
        assert_eq!(
            normalize_base_url(" https://netbox.example.test/netbox ").unwrap(),
            "https://netbox.example.test/netbox/"
        );
        let endpoint = devices_endpoint(
            "https://netbox.example.test/netbox/",
            Some("leaf & spine"),
            100,
        )
        .unwrap();
        assert_eq!(endpoint.path(), "/netbox/api/dcim/devices/");
        assert_eq!(
            status_endpoint("https://netbox.example.test/netbox/")
                .unwrap()
                .path(),
            "/netbox/api/status/"
        );
        assert_eq!(
            endpoint
                .query_pairs()
                .find(|(key, _)| key == "q")
                .unwrap()
                .1,
            "leaf & spine"
        );
        for invalid in [
            "http://netbox.example.test",
            "https://token@netbox.example.test",
            "https://netbox.example.test?token=secret",
            "not a url",
        ] {
            assert!(normalize_base_url(invalid).is_err());
        }
    }

    #[test]
    fn normalizes_netbox_devices_without_custom_fields_or_prefix_lengths() {
        let page = parse_devices(
            br#"{
                "count": 2,
                "next": "https://netbox.example.test/api/dcim/devices/?limit=2&offset=2",
                "results": [{
                    "id": 17,
                    "name": "leaf-01",
                    "status": {"value": "active", "label": "Active"},
                    "role": {"name": "Leaf"},
                    "device_type": {"model": "DCS-7050SX3", "manufacturer": {"name": "Arista"}},
                    "site": {"name": "DC1"},
                    "location": null,
                    "rack": {"name": "R01"},
                    "position": 21.0,
                    "serial": "JPE1234",
                    "primary_ip4": {"address": "192.0.2.17/24"},
                    "primary_ip6": null,
                    "tags": [{"name": "production"}],
                    "custom_fields": {"password": "must-not-be-exposed"}
                }, {
                    "id": 18,
                    "name": "server-01",
                    "status": "planned",
                    "role": null,
                    "device_type": {"display": "R760"},
                    "site": null,
                    "location": null,
                    "rack": null,
                    "position": null,
                    "serial": "",
                    "primary_ip4": null,
                    "primary_ip6": {"address": "2001:db8::18/64"},
                    "tags": []
                }]
            }"#,
            1,
        )
        .unwrap();

        assert_eq!(page.total, 2);
        assert!(page.truncated);
        assert_eq!(page.devices[0].host.as_deref(), Some("192.0.2.17"));
        assert_eq!(page.devices[0].vendor.as_deref(), Some("Arista"));
        assert_eq!(page.devices[0].tags, ["production"]);
        assert_eq!(page.devices[1].host.as_deref(), Some("2001:db8::18"));
        assert_eq!(page.devices[1].serial, None);
        assert!(!format!("{:?}", page.devices).contains("must-not-be-exposed"));
    }

    #[test]
    fn rejects_malformed_payloads_and_invalid_device_names() {
        assert!(parse_devices(br#"{"results": []}"#, 100).is_err());
        assert!(parse_devices(
            br#"{"count":1,"next":null,"results":[{"id":1,"name":"   "}]}"#,
            100,
        )
        .is_err());
    }
}
