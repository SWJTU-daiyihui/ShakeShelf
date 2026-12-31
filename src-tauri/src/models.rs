use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

fn default_sensitivity() -> f32 {
    0.65
}

fn default_min_reversals() -> u32 {
    3
}

fn default_edge_dock_side() -> String {
    "right".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ShelfConfig {
    #[serde(default = "default_true")]
    pub shake_enabled: bool,
    #[serde(default = "default_true")]
    pub require_mouse_down: bool,
    #[serde(default = "default_sensitivity")]
    pub sensitivity: f32,
    #[serde(default = "default_min_reversals")]
    pub min_reversals: u32,
    #[serde(default = "default_true")]
    pub always_on_top: bool,
    #[serde(default = "default_edge_dock_side")]
    pub edge_dock_side: String,
    #[serde(default)]
    pub auto_strip_exif: bool,
}

impl Default for ShelfConfig {
    fn default() -> Self {
        Self {
            shake_enabled: true,
            require_mouse_down: true,
            sensitivity: default_sensitivity(),
            min_reversals: default_min_reversals(),
            always_on_top: true,
            edge_dock_side: default_edge_dock_side(),
            auto_strip_exif: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ShelfBasket {
    pub id: String,
    pub name: String,
    pub accent: String,
    pub item_count: usize,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ShelfItem {
    pub id: String,
    pub basket_id: String,
    pub kind: String,
    pub name: String,
    pub source_path: String,
    pub staged_path: String,
    pub size_bytes: u64,
    pub added_at: String,
    pub preview_data_url: Option<String>,
    pub text_preview: Option<String>,
    pub exif_stripped: bool,
    pub dimensions: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ShelfStateSnapshot {
    pub active_basket_id: String,
    pub baskets: Vec<ShelfBasket>,
    pub items: Vec<ShelfItem>,
    pub config: ShelfConfig,
    pub is_docked_collapsed: bool,
    pub shake_trigger_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ActionResult {
    pub action: String,
    pub message: String,
    pub affected_count: usize,
    pub output_path: Option<String>,
    pub new_item: Option<ShelfItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ShakeSummonedPayload {
    pub x: i32,
    pub y: i32,
    pub count: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipc_structs_serialize_exact_camel_case_fields() {
        let cfg = ShelfConfig::default();
        let cfg_val = serde_json::to_value(&cfg).unwrap();
        assert_eq!(cfg_val["shakeEnabled"], true);
        assert_eq!(cfg_val["requireMouseDown"], true);
        assert_eq!(cfg_val["minReversals"], 3);
        assert_eq!(cfg_val["alwaysOnTop"], true);
        assert_eq!(cfg_val["edgeDockSide"], "right");
        assert_eq!(cfg_val["autoStripExif"], false);

        let basket = ShelfBasket {
            id: "default".into(),
            name: "默认暂存舱".into(),
            accent: "#E05A33".into(),
            item_count: 2,
            total_bytes: 4096,
        };
        let b_val = serde_json::to_value(&basket).unwrap();
        assert_eq!(b_val["itemCount"], 2);
        assert_eq!(b_val["totalBytes"], 4096);

        let item = ShelfItem {
            id: "item-1".into(),
            basket_id: "default".into(),
            kind: "image".into(),
            name: "photo.jpg".into(),
            source_path: "C:\\photo.jpg".into(),
            staged_path: "C:\\temp\\photo.jpg".into(),
            size_bytes: 2048,
            added_at: "14:20:00".into(),
            preview_data_url: Some("data:image/png;base64,AAA".into()),
            text_preview: None,
            exif_stripped: true,
            dimensions: Some("960 × 600".into()),
        };
        let i_val = serde_json::to_value(&item).unwrap();
        assert_eq!(i_val["basketId"], "default");
        assert_eq!(i_val["sourcePath"], "C:\\photo.jpg");
        assert_eq!(i_val["stagedPath"], "C:\\temp\\photo.jpg");
        assert_eq!(i_val["sizeBytes"], 2048);
        assert_eq!(i_val["addedAt"], "14:20:00");
        assert_eq!(i_val["previewDataUrl"], "data:image/png;base64,AAA");
        assert_eq!(i_val["exifStripped"], true);

        let snap = ShelfStateSnapshot {
            active_basket_id: "default".into(),
            baskets: vec![basket],
            items: vec![item.clone()],
            config: cfg,
            is_docked_collapsed: false,
            shake_trigger_count: 3,
        };
        let s_val = serde_json::to_value(&snap).unwrap();
        assert_eq!(s_val["activeBasketId"], "default");
        assert_eq!(s_val["isDockedCollapsed"], false);
        assert_eq!(s_val["shakeTriggerCount"], 3);

        let res = ActionResult {
            action: "copy_to_clipboard".into(),
            message: "已写入剪贴板".into(),
            affected_count: 1,
            output_path: None,
            new_item: Some(item),
        };
        let r_val = serde_json::to_value(&res).unwrap();
        assert_eq!(r_val["affectedCount"], 1);
        assert!(r_val["newItem"].is_object());
    }
}
