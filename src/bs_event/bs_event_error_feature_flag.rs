use serde::Serialize;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BsEventErrorFeatureFlag {
    pub feature_flag: String,
    pub variant: Option<String>
}

impl Into<Vec<BsEventErrorFeatureFlag>> for BsEventErrorFeatureFlag {
    fn into(self) -> Vec<BsEventErrorFeatureFlag> {
        [self].into()
    }
}