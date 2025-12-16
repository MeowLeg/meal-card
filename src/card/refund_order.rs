// 取消订单

use super::*;
use serde::{
    Serialize,
    Deserialize,
};

pub struct RefundOrder;

#[derive(Debug, Deserialize, Default)]
pub struct RefundOrderRequest {
    #[serde(rename="orderNo")]
    order_no: String, // mall
    #[serde(rename="subOrderNo")]
    sub_order_no: String, // mall
    #[serde(rename="notNotified")]
    not_notified: Option<i32>,
    #[serde(rename="accountId")]
    account_id: Option<String>,
    mobile: Option<String>,
}

#[derive(Debug, FromRow)]
pub struct RefundOrderQueryData {
    #[sqlx(rename="orderNo")]
    pub order_no: String,
    #[sqlx(rename="outOrderNo")]
    pub out_order_no: String, // mall
    #[sqlx(rename="outSubOrderNo")]
    pub out_sub_order_no: String, // mall
    #[sqlx(rename="accountId")]
    pub account_id: String,
    pub mobile: String,
}

#[derive(Debug, Serialize)]
pub struct RefundOrderBizData {
    #[serde(rename="orderNo")]
    order_no: String,
}

impl ExecSql<RefundOrderRequest> for RefundOrder {
    async fn handle_get(
        cfg_info: Extension<Arc<Config>>,
        params: Option<Query<RefundOrderRequest>>) -> Result<Json<Value>, AppError> {
        let mut prms = RefundOrderRequest::default();
        if let Some(Query(prms_)) = params {
            prms = prms_;
        }

        let mut conn = SqliteConnection::connect(&cfg_info.db_path).await?;
        let sql_sel = r#"
            select
                m.accountId, m.mobile,
                s.orderNo, s.outSubOrderNo,
                m.outOrderNo, m.accountId
            from mealOrder m, subOrder s where
                m.outOrderNo = s.outOrderNo
                and m.outOrderNo = ?
                and s.outSubOrderNo = ?
                and s.state > 0
        "#;
        let order_r = sqlx::query_as::<Sqlite, RefundOrderQueryData>(sql_sel)
            .bind(&prms.order_no)
            .bind(&prms.sub_order_no)
            .fetch_one(&mut conn)
            .await?;

        // 检查是否是该用户的订单
        let mut mobile = String::from(""); // 用于下面的查询用户公司
        if let Some(account_id) = prms.account_id {
            if let Some(mbl) = prms.mobile {
                if order_r.account_id != account_id || order_r.mobile != mbl {
                    return Err("invalid user info".into());
                }
                mobile = mbl;
            }
        }

        // 支付渠道退款流程
        let ptn = get_user_company_info(&cfg_info, &mobile).await?;
        match refund(
            &order_r,
            &ptn,
            &prms.not_notified,
            &cfg_info
        ).await {
            Ok(()) => Ok(Json(json!({
                "success": true,
                "errMsg": "order cancelled",
                "data": ""
            }))),
            Err(e) => Err(e)
        }
    }
}

pub async fn refund(
    order_r: &RefundOrderQueryData,
    ptn: &Partner,
    not_notified: &Option<i32>,
    cfg_info: &Config,
) -> Result<(), AppError> {
    let c = reqwest::Client::new();
    let biz_data = RefundOrderBizData {
        order_no: order_r.order_no.clone(),
    };
    let sig_str = sig::<RefundOrderBizData>(&ptn, &biz_data);
    let d = json!({
        "partnerId": &ptn.partner_id,
        "accessToken": &ptn.access_token,
        "bizData": &biz_data,
    });

    let resp = c.post(
        &cfg_info.refund_svr_url
    )
        .json(&d)
        .header("sign", sig_str)
        .send()
        .await?;
    if resp.status() == StatusCode::OK {
        let txt = resp.text().await?;
        let j_data: Value = serde_json::from_str(&txt)?;
        let state = if let Some(_) = not_notified {
            -2 // 未通知商城的退款用-2来表示
        } else {
            -1
        };
        println!("pay svr success: {:?}", &j_data);
        if j_data["code"] == String::from("10000") {
            let mut conn = SqliteConnection::connect(&cfg_info.db_path).await?;
            let mut tx = conn.begin().await?;
            // 退单成功或者已退单
            let sql_upt = r#"
                update mealOrder set state = ?, updatetime = ? where outOrderNo = ?
            "#;
            let _ = sqlx::query(sql_upt)
                .bind(state)
                .bind(now())
                .bind(&order_r.out_order_no)
                .execute(&mut tx)
                .await?;
            let sql_sub_upt = r#"
                update subOrder set state =?, updatetime =? where outOrderNo =? and outSubOrderNo =?
            "#;
            let _ = sqlx::query(sql_sub_upt)
                .bind(state)
                .bind(now())
                .bind(&order_r.out_order_no)
                .bind(&order_r.out_sub_order_no)
                .execute(&mut tx)
                .await?;
            // commit
            let _ = tx.commit().await?;
            return Ok(())
        } else {
            // 50021 重复退款等
            println!("json data is {:?}", &j_data);
            let msg = j_data["msg"].as_str().unwrap_or("");
            return Err(format!("错误提示: {}", msg).into());
        }
    } else {
        return Err("remote server failed".into());
    }
}