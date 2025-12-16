// 支付金额

use super::*;
use serde::{Deserialize, Serialize};
// use uuid::Uuid;
use std::i64;

pub struct PayPrice;

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PayPriceRequest {
    pub account_id: String,
    pub user_name: String,
    pub mobile: String,
    pub price: f64,
    pub out_order_no: String, // mall
    pub app_notify_url: String,
    pub sub_orders: Vec<SubOrder>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SubOrder {
    #[serde(default)]
    pub order_no: String,
    pub sub_order_id: String,
    pub merchant_id: String,
    pub merchant_name: String,
    #[serde(rename="totalMoney")]
    pub price: f64,
    pub goods: Vec<Good>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Good {
    // pub sub_order_id: String,
    pub name: String,
    // pub pic: String,
    // pub price: f64,
    // pub number: u32,
    // pub create_time: String,
}

#[derive(Debug, Serialize)]
struct PayPriceBizData {
    #[serde(rename = "userId")]
    user_id: String,
    #[serde(rename = "cardNo")]
    card_no: String,
    #[serde(rename = "diningHallId")]
    dining_hall_id: String,
    #[serde(rename = "cashierId")]
    cashier_id: String,
    // #[serde(rename="valueType")]
    // value_type: String,
    #[serde(rename = "deviceNo")]
    device_no: String,
    price: String,
    #[serde(rename = "payTime")]
    pay_time: String,
    #[serde(rename = "payType")]
    pay_type: String,
    #[serde(rename = "payPassword")]
    pay_password: String,
    #[serde(rename = "outTradeNo")]
    out_order_no: String,
    source: String,
    #[serde(rename = "groupTag")]
    group_tag: String,
}

#[derive(Debug, Serialize)]
pub struct PayPriceResponse {
    #[serde(rename = "orderNo")]
    order_no: String,
    #[serde(rename = "outTradeNo")]
    out_order_no: String,
}

#[allow(dead_code)]
fn hex_rev_card_no_to_digit(h: &str) -> Result<String, AppError> {
    let h_str: String = h.chars().rev().collect();
    let hex_i64 = i64::from_str_radix(&h_str, 16)?;
    Ok(format!("{:010}", hex_i64))
}

impl ExecSql<PayPriceRequest> for PayPrice {
    async fn handle_post(
        cfg_info: Extension<Arc<Config>>,
        params: Result<Json<PayPriceRequest>, JsonRejection>,
    ) -> Result<Json<Value>, AppError> {
        let mut prms: PayPriceRequest;
        if let Ok(Json(prms_)) = params {
            prms = prms_;
        } else {
            println!("parameters error: {:?}", params);
            return Err("parameters error".into());
        }

        // 检查账号合法性
        if cfg_info.if_check_account {
            let svr_mobile = get_user_mobile(&prms.account_id).await?;
            if svr_mobile != prms.mobile {
                return Err("invalid account info.".into());
            }
        }

        // 判断是否有足够的资金
        let user_info = get_user_balance(&cfg_info, &prms.mobile).await?;
        if user_info.total_balance < prms.price {
            return Err("not enough money".into());
        }

        let ptn = get_user_company_info(&cfg_info, &prms.mobile).await?;
        println!("partner info is {:?}", ptn);
        // 发起支付流程
        // 按照subOrder进行支付，并在临时变量里记录成功支付的子订单
        // 如果有一单支付失败，所有之前成功支付的订单被写入failedSubOrder表
        // 返回失败结果用于下面的条件检查
        match __pay_all_price(
            &mut prms,
            &ptn,
            &cfg_info.pay_price_svr_url,
            user_info.user_id,
            &user_info.card_no,
            &cfg_info.db_path,
        ).await {
            Ok(()) => {
                if let Ok(_success) = notify(
                    &cfg_info.notify_mall_svr_url,
                    &prms.out_order_no,
                    prms.price,
                    &cfg_info.notify_key,
                )
                .await
                {
                    let _ = write_notify_to_db(&cfg_info.db_path, &prms, 2).await?;
                    return Ok(Json(json!({
                        "success": true,
                        "errMsg": "",
                        "data": &prms.app_notify_url
                    })));
                } else {
                    let _ = write_notify_to_db(&cfg_info.db_path, &prms, 1).await?;
                    return Ok(Json(json!({
                        "success": true,
                        "errMsg": "商城通知失败.",
                        "data": ""
                    })));
                }
            },
            Err(e) => {
                return Err(e);
                // return Err("支付渠道异常".into());
            }
        }
    }
}


async fn __pay_price(
    out_order_no: &str,
    sub_order_id: &str,
    price: f64,
    ptn: &Partner,
    pay_price_svr_url: &str,
    user_id: u64,
    card_no: &str,
) -> Result<String, AppError> {
    let comb_sub_order_no = format!(
        "{}_{}",
        &out_order_no[3..out_order_no.len()],
        &sub_order_id[3..sub_order_id.len()]
    ); 
    let biz_data = PayPriceBizData {
        user_id: format!("{}", user_id),
        card_no: card_no.into(),
        dining_hall_id: ptn.hall_id.clone(),
        cashier_id: ptn.cashier_id.clone(),
        device_no: "".into(),
        price: format!("{:.2}", price),
        pay_type: "2".into(), // 刷卡
        pay_time: "".into(),
        pay_password: "".into(),
        out_order_no: comb_sub_order_no,
        source: "0".into(),
        group_tag: "0".into(),
    };
    let sig_str = sig::<PayPriceBizData>(&ptn, &biz_data);
    println!("sig_str: {:?}", &sig_str);
    let c = reqwest::Client::new();
    let d = json!({
        "partnerId": &ptn.partner_id,
        "accessToken": &ptn.access_token,
        "bizData": &biz_data,
        // "seqId": &seq_id
    });
    println!("d is {:?}", &d);
    let resp = c
        .post(pay_price_svr_url)
        .json(&d)
        .header("sign", sig_str)
        .send()
        .await?;
    println!("pay sub_order resp: {:?}", &resp);
    println!("---------------");
    if resp.status() == StatusCode::OK {
        let txt = resp.text().await?;
        println!("pay sub_order success text: {:?}", &txt);
        let j_data: Value = serde_json::from_str(&txt)?;
        if let Some(order_no) = j_data["data"]["orderNo"].as_str() {
            return Ok(order_no.into());
        }
        // 重复支付也属于失败 5003
    } else {
        println!("pay sub_order err text: {:?}", resp.text().await?);
    }

    Err("支付失败".into())
}

async fn __pay_all_price(
    prms: &mut PayPriceRequest,
    ptn: &Partner,
    pay_price_svr_url: &str,
    user_id: u64,
    card_no: &str,
    db_path: &str
) -> Result<(), AppError> {
    let mut payed_sub_orders: Vec<&mut SubOrder> = vec![];
    for so in prms.sub_orders.iter_mut() {
        match __pay_price(
            &prms.out_order_no,
            &so.sub_order_id,
            so.price,
            ptn,
            pay_price_svr_url,
            user_id,
            card_no,
        ).await {
            Ok(order_no) => {
                so.order_no = order_no;
                payed_sub_orders.push(so);
            },
            Err(e) => {
                // 需要回退的子订单，写入到数据库表中
                println!("---------------\npayed_sub_orders: {:?}", &payed_sub_orders);
                if payed_sub_orders.len() > 0 {
                    let mut conn = SqliteConnection::connect(&db_path)
                    .await?;
                    let sql = r#"
                        insert into failedSubOrder(
                            accountId, username, mobile, price,
                            orderNo, outOrderNo, outSubOrderNo
                        ) values(?,?,?,?,?,?,?)
                    "#;
                    for so in payed_sub_orders.into_iter() {
                        let _r = sqlx::query(sql)
                        .bind(&prms.account_id)
                        .bind(&prms.user_name)
                        .bind(&prms.mobile)
                        .bind(so.price)
                        .bind(&so.order_no)
                        .bind(&prms.out_order_no)
                        .bind(&so.sub_order_id)
                        .execute(&mut conn)
                        .await?;
                    }
                }
                return Err(e);
            }
        }
    }

    Ok(())
}