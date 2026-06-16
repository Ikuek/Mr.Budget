//! Backend API client (fetch wrapper). Conforms to `shared/openapi.yaml`.
//! Uses gloo-net. Every authenticated call attaches `Authorization: Bearer <token>`
//! (token read from app state / localStorage). A 401 surfaces as `UNAUTHORIZED`.

use gloo_net::http::{Request, RequestBuilder};
use serde::{Deserialize, Serialize};

use crate::models::{
    AuthResponse, Budget, Household, LineItem, Presign, Receipt, Transaction, User,
};

pub const API_BASE_URL: &str = "http://localhost:3000/api";

/// Returned as the `Err` when the server responds 401 (token missing/expired/revoked).
pub const UNAUTHORIZED: &str = "unauthorized";

// ---- low-level helpers ----
fn authed(builder: RequestBuilder) -> RequestBuilder {
    match crate::state::auth_token() {
        Some(tok) => builder.header("Authorization", &format!("Bearer {tok}")),
        None => builder,
    }
}

fn detail(body: &str, status: u16) -> String {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v.get("detail").and_then(|d| d.as_str()).map(str::to_string))
        .unwrap_or_else(|| format!("HTTP {status}"))
}

async fn parse_json<T: for<'de> Deserialize<'de>>(
    resp: gloo_net::http::Response,
) -> Result<T, String> {
    let status = resp.status();
    if status == 401 {
        return Err(UNAUTHORIZED.to_string());
    }
    if !(200..300).contains(&status) {
        return Err(detail(&resp.text().await.unwrap_or_default(), status));
    }
    resp.json::<T>().await.map_err(|e| e.to_string())
}

async fn expect_ok(resp: gloo_net::http::Response) -> Result<(), String> {
    let status = resp.status();
    if status == 401 {
        return Err(UNAUTHORIZED.to_string());
    }
    if !(200..300).contains(&status) {
        return Err(detail(&resp.text().await.unwrap_or_default(), status));
    }
    Ok(())
}

async fn get_json<T: for<'de> Deserialize<'de>>(url: String) -> Result<T, String> {
    let resp = authed(Request::get(&url))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    parse_json(resp).await
}

// ============================ auth / household ============================
#[derive(Serialize)]
struct RegisterBody<'a> {
    email: &'a str,
    password: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    display_name: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    invite_code: Option<&'a str>,
}

#[derive(Serialize)]
struct LoginBody<'a> {
    email: &'a str,
    password: &'a str,
}

pub async fn register(
    email: &str,
    password: &str,
    display_name: Option<&str>,
    invite_code: Option<&str>,
) -> Result<AuthResponse, String> {
    let body = RegisterBody {
        email,
        password,
        display_name,
        invite_code,
    };
    let resp = Request::post(&format!("{API_BASE_URL}/auth/register"))
        .json(&body)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    parse_json(resp).await
}

pub async fn login(email: &str, password: &str) -> Result<AuthResponse, String> {
    let resp = Request::post(&format!("{API_BASE_URL}/auth/login"))
        .json(&LoginBody { email, password })
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    parse_json(resp).await
}

pub async fn logout() -> Result<(), String> {
    let resp = authed(Request::post(&format!("{API_BASE_URL}/auth/logout")))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    expect_ok(resp).await
}

pub async fn me() -> Result<User, String> {
    get_json(format!("{API_BASE_URL}/auth/me")).await
}

pub async fn get_household() -> Result<Household, String> {
    get_json(format!("{API_BASE_URL}/household")).await
}

#[derive(Deserialize)]
struct InviteCode {
    invite_code: String,
}

pub async fn rotate_invite() -> Result<String, String> {
    let resp = authed(Request::post(&format!(
        "{API_BASE_URL}/household/invite:rotate"
    )))
    .send()
    .await
    .map_err(|e| e.to_string())?;
    let code: InviteCode = parse_json(resp).await?;
    Ok(code.invite_code)
}

pub async fn remove_member(member_id: &str) -> Result<(), String> {
    let resp = authed(Request::delete(&format!(
        "{API_BASE_URL}/household/members/{member_id}"
    )))
    .send()
    .await
    .map_err(|e| e.to_string())?;
    expect_ok(resp).await
}

// ============================ budget / data ============================
pub async fn get_budget() -> Result<Budget, String> {
    get_json(format!("{API_BASE_URL}/budget")).await
}

#[derive(Serialize)]
struct BudgetUpdate {
    budgeted: f64,
}

/// PATCH /api/categories/{id}/budget — set a category's budgeted amount; returns the updated budget.
pub async fn update_budget(category_id: &str, budgeted: f64) -> Result<Budget, String> {
    let resp = authed(Request::patch(&format!(
        "{API_BASE_URL}/categories/{category_id}/budget"
    )))
    .json(&BudgetUpdate { budgeted })
    .map_err(|e| e.to_string())?
    .send()
    .await
    .map_err(|e| e.to_string())?;
    parse_json(resp).await
}

pub async fn list_transactions() -> Result<Vec<Transaction>, String> {
    get_json(format!("{API_BASE_URL}/transactions")).await
}

#[derive(Serialize)]
struct PresignBody<'a> {
    filename: &'a str,
    content_type: &'a str,
}

pub async fn presign(filename: &str, content_type: &str) -> Result<Presign, String> {
    let resp = authed(Request::post(&format!("{API_BASE_URL}/receipts:presign")))
        .json(&PresignBody {
            filename,
            content_type,
        })
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    parse_json(resp).await
}

pub async fn start_parse(receipt_id: &str) -> Result<Receipt, String> {
    let resp = authed(Request::post(&format!(
        "{API_BASE_URL}/receipts/{receipt_id}:parse"
    )))
    .send()
    .await
    .map_err(|e| e.to_string())?;
    parse_json(resp).await
}

pub async fn get_line_items(receipt_id: &str) -> Result<Vec<LineItem>, String> {
    get_json(format!("{API_BASE_URL}/receipts/{receipt_id}/line-items")).await
}

#[derive(Serialize)]
struct LineItemPatch {
    category_id: Option<String>,
    amount: Option<f64>,
}

pub async fn patch_line_item(
    line_item_id: &str,
    category_id: Option<String>,
    amount: Option<f64>,
) -> Result<LineItem, String> {
    let resp = authed(Request::patch(&format!(
        "{API_BASE_URL}/line-items/{line_item_id}"
    )))
    .json(&LineItemPatch {
        category_id,
        amount,
    })
    .map_err(|e| e.to_string())?
    .send()
    .await
    .map_err(|e| e.to_string())?;
    parse_json(resp).await
}

#[derive(Clone, Debug, Deserialize)]
pub struct CommitResult {
    pub transaction_id: String,
    pub committed_line_items: u32,
}

pub async fn commit_receipt(receipt_id: &str) -> Result<CommitResult, String> {
    let resp = authed(Request::post(&format!(
        "{API_BASE_URL}/receipts/{receipt_id}:commit"
    )))
    .send()
    .await
    .map_err(|e| e.to_string())?;
    parse_json(resp).await
}
