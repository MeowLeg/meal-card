// 获取订单列表

use super::*;
use serde::Deserialize;

pub struct GetOrderList;

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all="camelCase")]
pub struct GetOrderListRequest {
    page: u32,
    page_size: u32,
    search_word: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all="camelCase")]
#[sqlx(rename_all="camelCase")]
pub struct GetOrderListResponse {
    id: i32,
    order_no: String,
    out_order_no: String,
    price: f32,
    account_id: String,
    username: String,
    mobile: String,
    state: i32,
    logtime: String
}

impl ExecSql<GetOrderListRequest> for GetOrderList {
    async fn handle_get(
        cfg_info: Extension<Arc<Config>>, params: Option<Query<GetOrderListRequest>>
    ) -> Result<Json<Value>, AppError> {
        let mut prms = GetOrderListRequest::default();
        if let Some(Query(prms_)) = params {
            prms = prms_;
        }
        let mut conn = SqliteConnection::connect(&cfg_info.db_path).await?;
        let post_fix = match prms.search_word {
            None => String::from(""),
            Some(s_w) => {
                if s_w != String::from("") {
                    format!("and mobile = '{}'", s_w)
                } else {
                    String::from("")
                }
            }
        };
        let sql_sel = format!(r#"
            select * from mealOrder where 1=1 {} order by id desc limit {} offset {}
        "#, post_fix, prms.page_size, (prms.page-1) * prms.page_size);
        let rs = sqlx::query_as::<Sqlite, GetOrderListResponse>(&sql_sel)
            .fetch_all(&mut conn)
            .await?;
        Ok(Json(json!({
            "success": true,
            "errMsg": "",
            "data": rs
        })))
    }
}