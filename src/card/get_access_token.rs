// 获取access token

use super::*;
use serde::Deserialize;

pub struct GetAccessToken;

#[derive(Debug, Deserialize, Default)]
pub struct GetAccessTokenRequest {
    partner_name: String
}

impl ExecSql<GetAccessTokenRequest> for GetAccessToken {
    async fn handle_get(
        cfg_info: Extension<Arc<Config>>,
        params: Option<Query<GetAccessTokenRequest>>
    ) -> Result<Json<Value>, AppError> {
        let mut prms = GetAccessTokenRequest::default();
        if let Some(Query(prms_)) = params {
            prms = prms_;
        }
        let mut a_t = String::from("");
        if prms.partner_name == "news_center" {
            a_t = get_access_token(
                &cfg_info.news_center,
                &cfg_info.access_token_svr_url
            ).await?;
        } else if prms.partner_name == "puzhu_mc" {
            a_t = get_access_token(
                &cfg_info.puzhu_mc,
                &cfg_info.access_token_svr_url
            ).await?;
        }
        return Ok(Json(json!({
            "success": true,
            "errMsg": "",
            "data": a_t,
        })));
    }
}