// 获取订单总数

use super::*;
use serde::Deserialize;

pub struct GetOrderCnt;

#[derive(Debug, Deserialize, Default)]
pub struct GetOrderCntRequest {
    #[serde(rename="searchWord")]
    search_word: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct GetOrderCntResponse {
    cnt: u32,
}

impl ExecSql<GetOrderCntRequest> for GetOrderCnt {
    async fn handle_get(
        cfg_info: Extension<Arc<Config>>, params: Option<Query<GetOrderCntRequest>>
    ) -> Result<Json<Value>, AppError> {
        let mut prms = GetOrderCntRequest::default();
        if let Some(Query(prms_)) = params {
            prms = prms_;
        }
        let mut conn = SqliteConnection::connect(&cfg_info.db_path).await?;
        let mut sql_sel = String::from("select count(*) as cnt from mealOrder");
        if let Some(s_w) = prms.search_word {
            if s_w != String::from("") {
                sql_sel = format!("{} {}'{}'", sql_sel, " where mobile = ", s_w);
            }
        }
        let r = sqlx::query_as::<Sqlite, GetOrderCntResponse>(&sql_sel)
            .fetch_one(&mut conn)
            .await?;
        Ok(Json(json!({
            "success": true,
            "errMsg": "",
            "data": r.cnt
        })))
    }
}
