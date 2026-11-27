use serde::Serialize;

#[derive(Serialize)]
pub struct CheckResult {
  pub tools: Vec<String>,
}
