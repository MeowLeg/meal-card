// 回退失败的子订单

use super::*;
use serde::Deserialize;

pub struct RefundFailed;

#[derive(Debug, Deserialize, Default)]
pub struct RefundFailedRequest {}

impl ExecSql<RefundFailedRequest> for RefundFailed {
    async fn handle_get(
        cfg_info: Extension<Arc<Config>>,
        _params: Option<Query<RefundFailedRequest>>)
    -> Result<Json<Value>, AppError> {
        let mut conn = SqliteConnection::connect(&cfg_info.db_path).await?;
        let sql_sel = r#"
            select * from failedSubOrder where state = 0
        "#;
        let failed_orders= sqlx::query_as::<Sqlite, RefundOrderQueryData>(sql_sel)
            .fetch_all(&mut conn)
            .await?;
        let mut refund_cnt: u32 = 0;
        if failed_orders.len() > 0 {
            let ptn = get_user_company_info(&cfg_info, &failed_orders[0].mobile).await?;
            let sql_upt = r#"
                update failedSubOrder set state = 1 where orderNo = ?
            "#;
            for fo in failed_orders.iter() {
                if let Ok(()) = refund(fo, &ptn, &None, &cfg_info).await {
                    let _ = sqlx::query(sql_upt)
                        .bind(&fo.order_no)
                        .execute(&mut conn)
                        .await?;
                    refund_cnt += 1;
                }
            }
        }

        Ok(Json(json!({
            "success": true,
            "errMsg": "",
            "data": refund_cnt
        })))
    }
}