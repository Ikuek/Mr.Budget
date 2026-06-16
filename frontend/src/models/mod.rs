//! Type definitions (line item / transaction / budget / receipt). Aligned with backend `shared/openapi.yaml`.

use serde::{Deserialize, Serialize};

/// Budget category (envelope). `id` is a server-assigned opaque string.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub budgeted: f64,
    pub spent: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub name: String,
    pub categories: Vec<Category>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Budget {
    pub month: String,
    pub scope_label: String,
    pub ready_to_assign: f64,
    pub groups: Vec<Group>,
}

/// Receipt line item (per-row, the core of splitting).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LineItem {
    pub id: String,
    pub raw_name: String,
    pub amount: f64,
    #[serde(default)]
    pub category_id: Option<String>,
    #[serde(default)]
    pub category_guess: Option<String>,
    #[serde(default)]
    pub confidence: Option<f64>,
    #[serde(default = "default_assigned_by")]
    pub assigned_by: String,
}

fn default_assigned_by() -> String {
    "ai".to_string()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Receipt {
    pub id: String,
    #[serde(default)]
    pub merchant: Option<String>,
    #[serde(default)]
    pub total: Option<f64>,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Presign {
    pub receipt_id: String,
    pub upload_url: String,
    pub image_key: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub occurred_on: String,
    pub amount: f64,
    #[serde(default)]
    pub merchant: Option<String>,
    #[serde(default)]
    pub receipt_id: Option<String>,
}

/// The authenticated user + their household (shared budget).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub email: String,
    #[serde(default)]
    pub display_name: Option<String>,
    pub household_id: String,
    pub household_name: String,
    pub role: String, // owner / member
}

impl User {
    pub fn is_owner(&self) -> bool {
        self.role == "owner"
    }
    /// Best display label for the user.
    pub fn label(&self) -> String {
        self.display_name
            .clone()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| self.email.clone())
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Member {
    pub id: String,
    pub email: String,
    #[serde(default)]
    pub display_name: Option<String>,
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Household {
    pub id: String,
    pub name: String,
    pub owner_id: String,
    pub members: Vec<Member>,
    #[serde(default)]
    pub invite_code: Option<String>,
}

/// Light / dark theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    pub fn slug(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }

    pub fn toggled(self) -> Theme {
        match self {
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::Light,
        }
    }
}
