// 通知商城已支付

use super::*;
use serde::Deserialize;

pub struct NotifyMall;

#[derive(Debug, Deserialize, Default)]
pub struct NotifyMallRequest {
    #[serde(rename="orderId")]
    order_id: String,
    #[serde(rename="totalMoney")]
    total_money: f64,
}

#[derive(Debug, Serialize)]
pub struct NotifyMallResponse;

impl ExecSql<NotifyMallRequest> for NotifyMall {
    async fn handle_get(
        cfg_info: Extension<Arc<Config>>,
        params: Option<Query<NotifyMallRequest>>
    ) -> Result<Json<Value>, AppError> {
        let prms: NotifyMallRequest;
        if let Some(Query(prms_)) = params {
            prms = prms_;
        } else {
            println!("{:?}", &params);
            return Err("need orderId".into());
        }

        if let Ok(_success) = notify(
            &cfg_info.notify_mall_svr_url,
            &prms.order_id,
            prms.total_money,
            &cfg_info.notify_key
        ).await {
            let _ = update_notify_to_db(&cfg_info.db_path, &prms.order_id).await?;
            return Ok(Json(json!({
                "success": true,
                "errMsg": "商城通知成功",
                "data": ""
            })));
        } else {
            return Err("商城通知失败".into());
        }
    }
}