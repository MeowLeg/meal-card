// 获取用户信息

use super::*;
use serde::{Deserialize, Serialize};

pub struct GetUserInfo;

#[derive(Debug, Deserialize, Default)]
pub struct GetUserInfoRequest {
    mobile: String,
}

#[derive(Debug, Serialize)]
pub struct GetUserInfoBizData {
    #[serde(rename="type")]
    pub tp: u32,
    pub value: String,
}

#[derive(Debug, Serialize, Default)]
pub struct GetUserInfoResponse {
    #[serde(rename="userId")]
    pub user_id: u64,
    #[serde(rename="cardNo")]
    pub card_no: String,
    #[serde(rename="bonusBalance")]
    pub bonus_balance: f64,
    #[serde(rename="subsidyBalance")]
    pub subsidy_balance: f64,
    #[serde(rename="cashDepositBalance")]
    pub cash_deposit_balance: f64,
    #[serde(rename="totalBalance")]
    pub total_balance: f64
}

impl ExecSql<GetUserInfoRequest> for GetUserInfo {
    async fn handle_get(
        cfg_info: Extension<Arc<Config>>,
        params: Option<Query<GetUserInfoRequest>>) -> Result<Json<Value>, AppError> {
        let mut prms = GetUserInfoRequest::default();
        if let Some(Query(prms_)) = params {
            prms = prms_;
        }
        let balance_resp = get_user_balance(
            &cfg_info,
            &prms.mobile
        ).await?;
        Ok(Json(json!({
            "success": true,
            "errMsg": "",
            "data": balance_resp,
        })))
    }
}
