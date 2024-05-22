use serde::Serialize;

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FeatureFlag {
    pub feature_flag: String,
    pub variant: Option<String>
}

impl Into<Vec<FeatureFlag>> for FeatureFlag {
    fn into(self) -> Vec<FeatureFlag> {
        [self].into()
    }
}

impl Into<Option<Vec<FeatureFlag>>> for FeatureFlag {
    fn into(self) -> Option<Vec<FeatureFlag>> {
        Some([self].into())
    }
}