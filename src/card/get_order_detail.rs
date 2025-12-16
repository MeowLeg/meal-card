// 获取订单的详情

use super::*;
use serde::Deserialize;

pub struct GetOrderDetail;

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all="camelCase")]
pub struct GetOrderDetailRequest {
    order_no: String,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all="camelCase")]
#[sqlx(rename_all="camelCase")]
pub struct GetOrderDetailResponse {
    out_sub_order_no: String,
    merchant_id: String,
    merchant_name: String,
    name: String,
    pic: String,
    price: f32,
    number: u32,
}

impl ExecSql<GetOrderDetailRequest> for GetOrderDetail {
    async fn handle_get(
        cfg_info: Extension<Arc<Config>>, params: Option<Query<GetOrderDetailRequest>>
    ) -> Result<Json<Value>, AppError> {
        let mut conn = SqliteConnection::connect(&cfg_info.db_path).await?;
        let prms = if let Some(Query(prms_)) = params {
            prms_
        } else {
            GetOrderDetailRequest::default()
        };
        let sql_sel = r#"
            select s.outSubOrderNo as outSubOrderNo, s.merchantId as merchantId,
            s.merchantName as merchantName, g.name as name, g.pic as pic, g.price as price,
            g.number as number
            from subOrder s
            left join good g on g.outSubOrderNo = s.outSubOrderNo
            where s.outOrderNo = ?
        "#;
        let rs = sqlx::query_as::<Sqlite, GetOrderDetailResponse>(sql_sel)
            .bind(prms.order_no)
            .fetch_all(&mut conn)
            .await?;
        Ok(Json(json!({
            "success": true,
            "errMsg": "",
            "data": rs
        })))
    }
}