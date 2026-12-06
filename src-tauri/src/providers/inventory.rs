use serde::Serialize;

use crate::error::AppError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum InventoryCapability {
    ListDevices,
    SearchDevices,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InventoryProviderDescriptor {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub read_only: bool,
    pub capabilities: &'static [InventoryCapability],
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InventoryDevice {
    pub provider_id: &'static str,
    pub external_id: String,
    pub name: String,
    pub host: Option<String>,
    pub status: Option<String>,
    pub role: Option<String>,
    pub device_type: Option<String>,
    pub vendor: Option<String>,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub site: Option<String>,
    pub location: Option<String>,
    pub rack: Option<String>,
    pub rack_position: Option<f64>,
    pub tags: Vec<String>,
}

const NETBOX_CAPABILITIES: &[InventoryCapability] = &[
    InventoryCapability::ListDevices,
    InventoryCapability::SearchDevices,
];

const PROVIDERS: &[InventoryProviderDescriptor] = &[InventoryProviderDescriptor {
    id: "netbox",
    name: "NetBox",
    version: "1.0.0",
    read_only: true,
    capabilities: NETBOX_CAPABILITIES,
}];

pub(crate) fn providers() -> &'static [InventoryProviderDescriptor] {
    PROVIDERS
}

pub(crate) fn provider(id: &str) -> Result<&'static InventoryProviderDescriptor, AppError> {
    PROVIDERS
        .iter()
        .find(|provider| provider.id == id)
        .ok_or_else(|| AppError::Validation("Unsupported inventory provider".into()))
}

#[cfg(test)]
mod tests {
    use super::{provider, providers, InventoryCapability};

    #[test]
    fn registry_exposes_only_stable_read_only_inventory_capabilities() {
        let netbox = provider("netbox").unwrap();
        assert_eq!(netbox.id, "netbox");
        assert_eq!(netbox.version, "1.0.0");
        assert!(netbox.read_only);
        assert_eq!(
            netbox.capabilities,
            [
                InventoryCapability::ListDevices,
                InventoryCapability::SearchDevices,
            ]
        );
        assert!(providers().iter().all(|provider| provider.read_only));
        assert!(provider("unknown").is_err());
    }
}
