pub mod get_access_token;
pub mod get_user_info;
pub mod pay_price;
pub mod refund_order;
pub mod get_mall_order_info;
pub mod get_order_cnt;
pub mod get_order_list;
pub mod get_order_detail;
pub mod notify_mall;
pub mod refund_failed;

use std::{
    time::{SystemTime, UNIX_EPOCH},
    collections::HashMap,
};
use std::error::Error;
use std::sync::Arc;
use axum::{
    Json,
    response::{
        Response as Ax_Response,
        IntoResponse,
        Redirect,
    },
    http::{
        StatusCode as Ax_StatusCode,
        header::HeaderMap,
    },
    extract::{
        Query,
        Extension,
        rejection::JsonRejection,
    }
};
use serde::Serialize;
use serde_json::{
    Value,
    json,
    Map,
};
use super::Config;
use rand::{
    thread_rng,
    Rng,
    distributions::Alphanumeric,
};
use chrono::prelude::*;
use reqwest::{
    StatusCode,
    Response,
    Url,
};
use sha256::digest;
#[allow(unused_imports)]
use sqlx::{
    Connection,
    sqlite::Sqlite,
    FromRow,
    SqliteConnection,
};
use crate::{card::get_user_info::{GetUserInfoBizData, GetUserInfoResponse}, Partner};
use crate::card::pay_price::PayPriceRequest;
use crate::card::refund_order::{RefundOrderQueryData, refund};

#[derive(Debug)]
pub struct AppError(Box<dyn Error+Send+Sync>);

impl IntoResponse for AppError {
    fn into_response(self) -> Ax_Response {
        let j = json!({
            "success": false,
            "errMsg": format!("{}", self.0),
            "data": "",
        }).to_string();
        Ax_Response::builder()
            .status(Ax_StatusCode::OK)
            .header("Content-Type", "application/json")
            .body(j.into()).unwrap()
    }
}

impl<E> From<E> for AppError
    where
        E: Into<Box<dyn Error+Send+Sync>>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}

#[allow(dead_code)]
pub trait ExecSql<T> {
    async fn handle_post(
        _cfg_info: Extension<Arc<Config>>,
        _params: Result<Json<T>, JsonRejection>
    ) -> Result<Json<Value>, AppError> {
        Ok(Json(json!({})))
    }

    async fn handle_post_redirect(
        _cfg_info: Extension<Arc<Config>>,
        _params: Result<Json<T>, JsonRejection>
    ) -> Result<Redirect, AppError> {
        Err("not redirected".into())
    }

    async fn handle_get(
        _cfg_info: Extension<Arc<Config>>,
        _params: Option<Query<T>>
    ) -> Result<Json<Value>, AppError> {
        Ok(Json(json!({})))
    }

    async fn handle_get_redirect(
        _cfg_info: Extension<Arc<Config>>,
        _params: Option<Query<T>>
    ) -> Result<Redirect, AppError> {
        Err("not redirected".into())
    }

    async fn handle_get_with_response_headers(
        _cfg_info: Extension<Arc<Config>>,
        _params: Option<Query<T>>
    ) -> Result<(HeaderMap, Json<Value>), AppError> {
        let hm = HeaderMap::new();
        Ok(
            (
                hm,
                Json(json ! ({}))
            )
        )
    }
}

pub fn now() -> String {
    let n = Local::now();
    format!(
        "{}-{:02}-{:02} {:02}:{:02}:{:02}",
        n.year(),
        n.month(),
        n.day(),
        n.hour(),
        n.minute(),
        n.second()
    )
}

#[allow(dead_code)]
pub fn random_str(n: usize) -> String {
    // n = 32
    thread_rng()
        .sample_iter(&Alphanumeric)
        .take(n)
        .map(char::from)
        .collect()
}

fn _sig<T: Serialize>(ptn: &Partner, json_data: Value) -> String {
    let j = json_data.to_string();
    // println!("string is {}cmjtxssc123", &j);

    format!("{:x}", md5::compute(
        // format!("{}cmjtxssc123", j)
        format!("{}{}", j, &ptn.partner_secret)
    ))
}

pub fn sig<T: Serialize>(ptn: &Partner, biz_data: &T) -> String {
    _sig::<T>(ptn, json!({
        "partnerId": &ptn.partner_id,
        "accessToken": &ptn.access_token,
        "bizData": biz_data,
    }))
}

#[allow(dead_code)]
pub fn sig_with_seq_id<T: Serialize>(ptn: &Partner, biz_data: &T, seq_id: &str) -> String {
    _sig::<T>(ptn, json!({
        "partnerId": &ptn.partner_id,
        "accessToken": &ptn.access_token,
        "bizData": biz_data,
        "seqId": seq_id,
    }))
}

pub async fn get_access_token(cfg: &Partner, access_token_svr_url: &str) -> Result<String, AppError> {
    let c = reqwest::Client::new();
    let mut d = HashMap::new();
    // d.insert("partnerId", "cmjtxssc");
    // d.insert("partnerSecret", "cmjtxssc123");
    d.insert("partnerId", &cfg.partner_id);
    d.insert("partnerSecret", &cfg.partner_secret);
    let resp = c.post(access_token_svr_url)
        .json(&d)
        .send()
        .await?;
    if resp.status() == StatusCode::OK {
        let txt = resp.text().await?;
        let j_data: Value =  serde_json::from_str(&txt)?;
        if let Some(a_t)  = j_data["data"]["accessToken"].as_str() {
            return Ok(a_t.into())
        } else {
            println!("{:?}", &j_data);
        }
    } else {
        println!("resp error: {:?}", resp);
    }
    Err("access token not got".into())
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all="camelCase")]
#[sqlx(rename_all="camelCase")]
struct UserCompany {
    company: String
}

pub async fn get_user_company_info(cfg: &Config, mobile: &str) -> Result<Partner, AppError> {
    let mut conn = SqliteConnection::connect(&cfg.db_path).await?;
    let sql_sel = r#"
        select company from stuff where phone = ?
    "#;
    let rtl_row = sqlx::query_as::<Sqlite, UserCompany>(sql_sel)
        .bind(mobile)
        .fetch_one(&mut conn)
        .await;
    if let Ok(r) = rtl_row {
        if r.company == "puzhu_mc" {
            Ok(Partner {
                hall_id: cfg.puzhu_mc.hall_id.clone(),
                cashier_id: cfg.puzhu_mc.cashier_id.clone(),
                partner_id: cfg.puzhu_mc.partner_id.clone(),
                partner_secret: cfg.puzhu_mc.partner_secret.clone(),
                access_token: cfg.puzhu_mc.access_token.clone(),
            })
        } else {
            Err("not found".into())
        }
    } else {
        // 默认找不到的话，就是新闻中心的员工
        Ok(Partner {
            hall_id: cfg.news_center.hall_id.clone(),
            cashier_id: cfg.news_center.cashier_id.clone(),
            partner_id: cfg.news_center.partner_id.clone(),
            partner_secret: cfg.news_center.partner_secret.clone(),
            access_token: cfg.news_center.access_token.clone(),
        })
    }
}

pub async fn get_user_balance(cfg: &Config, mobile: &str) -> Result<GetUserInfoResponse, AppError> {
    let biz_data = GetUserInfoBizData {
        tp: 4,
        value: mobile.into()
    };
    let ptn = get_user_company_info(cfg, mobile).await?;
    let sig_str = sig::<GetUserInfoBizData>(&ptn, &biz_data);
    // let svr_url = "https://sc-api-sync.zhihuishitang.net/sync/openApi/user/V2/getDetail";
    let c = reqwest::Client::new();
    let d = json!({
        "partnerId": &ptn.partner_id,
        "accessToken": &ptn.access_token,
        "bizData": &biz_data
    });
    println!("user info biz_data is: {:?}", &d);
    let resp = c.post(&cfg.user_info_svr_url)
        .json(&d)
        .header("sign", sig_str)
        .send()
        .await?;
    if resp.status() == StatusCode::OK {
        let txt = resp.text().await?;
        // println!("user info is {}", &txt);
        let j_data: Value = serde_json::from_str(&txt)?;
        // println!("json is {:?}", &j_data);
        if let Some(d) = j_data["data"][0].as_object() {
            let user_id = d["id"].as_u64().unwrap_or(0);
            let card_no= String::from(d["cardNo"].as_str().unwrap_or(""));
            let bonus_balance = d["bonusBalance"].as_f64().unwrap_or(0.0);
            let subsidy_balance = d["subsidyBalance"].as_f64().unwrap_or(0.0);
            let cash_deposit_balance = d["cashDepositBalance"].as_f64().unwrap_or(0.0);
            let total_balance = d["totalBalance"].as_f64().unwrap_or(0.0);
            return Ok(GetUserInfoResponse {
                user_id,
                card_no,
                bonus_balance,
                subsidy_balance,
                cash_deposit_balance,
                total_balance,
            });
        } else {
            println!("json error: {:?}", j_data);
        }
    } else {
        println!("resp error: {:?}", resp);
    }

    Err("not get user balance".into())
}

// 获取用户手机号码
#[allow(dead_code)]
pub fn tm_sig<'a>(v: &'a mut Value, appkey: String, appsecret: String) -> &'a Value {
    // timestamp
    let timestamp = format!("{}", SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis());
    // noncestr
    let noncestr = random_str(32usize);
    // appkey
    // signature
    let mut v_str = format!(
        "{}&&{}&&{}&&{}",
        timestamp, appkey,
        appsecret, noncestr,
    );
    if let Value::Object(m) = v {
        let mut vs: Vec<String> = m
            .keys()
            .map(|k| String::from(k))
            .collect();
        vs.sort();
        for v in vs.iter() {
            if let Some(v_s) = m[v].as_str() {
                if v_str.len() == 0 {
                    v_str = v_s.into();
                } else {
                    v_str = format!("{}&&{}", v_str, v_s);
                }
            }
        }
        // println!("vs string is {}", v_str);
    }
    let signature = format!("{:x}", md5::compute(v_str));
    // println!("{:?}", signature);
    // sig
    v["timestamp"] = Value::String(timestamp);
    v["noncestr"] = Value::String(noncestr);
    v["appkey"] = Value::String(appkey);
    v["signature"] = Value::String(signature);
    v
}

async fn __get_from_tm(url: String, qry: Value) -> Result<Response, AppError> {
    let mut mj: Map<String, Value> = Map::new();
    if let Value::Object(m) = qry {
        mj = m;
    }
    let mut vs: Vec<(String, String)> = vec![];
    for v in mj.iter() {
        vs.push((String::from(v.0), String::from(v.1.as_str().unwrap())));
    }
    let url = Url::parse_with_params(
        &url,
        vs
    )?;
    let resp = reqwest::get(url)
        .await?;
    Ok(resp)
}

#[allow(dead_code)]
pub async fn get_user_mobile(account_id: &str) -> Result<String, AppError> {
    // 获取用户电话号码.
    let mut qry = json!({
        "accountId": account_id,
        "connectNo": "02bff9fced9e0df2",
    });
    let _ = tm_sig(
        &mut qry,
        "UjqYr2EfAzIfFryYviURbAz2".into(),
        "b88f8a7a2ef9da50bbe3368bcd664f3b".into()
    );
    let resp = __get_from_tm(
        "https://vcms.tmuyun.com/openapi/v2/account_detail".into(),
        qry
    ).await;
    println!("{:?}", &resp);
    if let Ok(resp_) = resp {
        if resp_.status() == StatusCode::OK {
            let txt = resp_.text().await?;
            let jsn: Value = serde_json::from_str(&txt)?;
            if jsn["code"] == 0 {
                let d_ = &jsn["data"]["mobile"];
                if let Value::String(d) = d_ {
                    return Ok(d.clone())
                }
            }
        }
    }
    Err("mobile not found".into())
}

// 通知提醒
#[derive(Debug, Serialize)]
#[serde(rename_all="camelCase")]
struct NotifyBizData {
    order_id: String,
    status: i32,
    total_money: f64,
    sign: String
}

async fn notify(svr_url: &str, order_id: &str, total_money: f64, notify_key: &str) -> Result<String, AppError> {
    let s = format!(
        "orderId={}&status=1&totalMoney={}{}",
        order_id, format!("{:.1}", total_money),
        notify_key
    );
    println!("s is {}", &s);
    let sign_str = digest(s).to_uppercase();
    println!("sign is {}", &sign_str);
    let c = reqwest::Client::new();
    let d = NotifyBizData {
        order_id: String::from(order_id),
        status: 1,
        total_money,
        sign: sign_str,
    };
    println!("biz data is {:?}", &d);
    // post urlencoded
    let resp = c.post(
        svr_url,
    )
        .form(&d)
        .send()
        .await?;
    if resp.status() == StatusCode::OK {
        let txt = resp.text().await?;
        if txt != String::from("SUCCESS") {
            println!("notify success: {}", txt);
            Err(format!("notify error txt: {}", txt).into())
        } else {
            println!("SUCCESS");
            Ok(txt)
        }
    } else {
        Err(format!("notify error: {:?}", resp).into())
    }
}

async fn write_notify_to_db(
    db_path: &str,
    // order_no: &str,
    prms: &PayPriceRequest,
    state: i32,
) -> Result<(), AppError> {
    let mut conn = SqliteConnection::connect(&db_path)
        .await?;
    let sql_ist = r#"
            insert into mealOrder(
                outOrderNo, price, accountId, username, mobile, state
            ) values(?,?,?,?,?,?)
        "#;
    let _r = sqlx::query(sql_ist)
        .bind(&prms.out_order_no)
        .bind(&prms.price)
        .bind(&prms.account_id)
        .bind(&prms.user_name)
        .bind(&prms.mobile)
        .bind(state)
        .execute(&mut conn)
        .await?;
    let sql_m_ist = r#"
            insert into subOrder(orderNo, outOrderNo, outSubOrderNo, merchantId, merchantName, good, state)
            values(?,?,?,?,?,?,?)
        "#;
    // let sql_g_ist = r#"
    //         insert into good(orderNo, outSubOrderNo, name, pic, price, number, createtime)
    //         values(?,?,?,?,?,?)
    //     "#;
    println!("sub orders is {:?}", prms.sub_orders);
    for so in prms.sub_orders.iter() {
        let r = sqlx::query(sql_m_ist)
            .bind(&so.order_no)
            .bind(&prms.out_order_no)
            .bind(&so.sub_order_id)
            .bind(&so.merchant_id)
            .bind(&so.merchant_name)
            .bind(&so.goods[0].name)  //大约是一个商品
            .bind(state)
            .execute(&mut conn)
            .await?;
        println!("sub orders: {:?}", r);
        // for g in so.goods.iter() {
        //     let r = sqlx::query(sql_g_ist)
        //         .bind(&g.sub_order_id)
        //         .bind(&g.name)
        //         .bind(&g.pic)
        //         .bind(&g.price)
        //         .bind(&g.number)
        //         .bind(&g.create_time)
        //         .execute(&mut conn)
        //         .await?;
        //     println!("good: {:?}", r);
        // }
    }

    Ok(())
}


async fn update_notify_to_db(
    db_path: &str,
    out_order_no: &str,
) -> Result<(), AppError> {
    let mut conn = SqliteConnection::connect(&db_path).await?;
    let sql_upt = r#"
        update mealOrder set state = 2 where outOrderNo = ?
    "#;
    let _r = sqlx::query(sql_upt)
        .bind(out_order_no)
        .execute(&mut conn)
        .await?;
    let sql_upt_sub = r#"
        update subOrder set state = 2 where outOrderNo = ?
    "#;
    let _r = sqlx::query(sql_upt_sub)
        .bind(out_order_no)
        .execute(&mut conn)
        .await?;

    Ok(())
}
