use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct HomeBanner {
    pub title: String,
    // Tabs opened before this release still render the markdown themselves; remove once the next release has shipped.
    pub content: String,
    pub starts_at: Option<DateTime<Utc>>,
}

impl HomeBanner {
    #[cfg(feature = "ssr")]
    pub fn from_model_ignore_display(model: db_lib::models::HomeBanner) -> Self {
        Self {
            title: model.title,
            content: model.content,
            starts_at: model.starts_at,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RenderedHomeBanner {
    pub title: String,
    pub content: String,
    pub content_html: String,
    pub starts_at: Option<DateTime<Utc>>,
}
