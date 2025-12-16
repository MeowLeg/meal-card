// 获取商城订单的信息

use super::*;
use serde::Deserialize;

pub struct GetMallOrderInfo;

#[derive(Debug, Deserialize, Default)]
pub struct GetMallOrderInfoRequest {
    #[serde(rename="orderId")]
    order_id: String,
}

// 获取商城订单信息
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all="camelCase")]
pub struct Good {
    // id: i32,
    order_id: String,
    sub_order_id: String,
    name: String,
    #[serde(default)]
    pic: String,
    price: f64,
    number: u32,
    create_time: String
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Merchant {
    order_id: String,
    merchant_id: String,
    merchant_name: String,
    goods: Vec<Good>,
    total_money: f64,
}

#[derive(Debug, Serialize, Default)]
#[serde(rename_all="camelCase")]
pub struct MallOrderInfo {
    order_id: String,
    total_amount: f64,
    app_notify_url: String,
    merchants: Vec<Merchant>
}
async fn get_mall_order_info(svr_url: &str) -> Result<MallOrderInfo, AppError> {
    let c = reqwest::Client::new();
    let resp = c.get(svr_url)
        .header("Authorization", "Interface meal&&&63b642b3ecf05519ec3a9a9a2105653f")
        .send()
        .await?;
    if resp.status() == StatusCode::OK {
        let txt = resp.text().await?;
        println!("{}", &txt);
        let j_data: Value = serde_json::from_str(&txt)?;
        let mut ret = MallOrderInfo::default();
        if let Some(code) = j_data["code"].as_u64() {
            if code != 200 {
                return Err("server response error".into())
            }
            let data = &j_data["data"];
            // order_id
            if let Some(order_id) = data["orderId"].as_str() {
                ret.order_id = order_id.into();
            }
            // total_amount
            if let Some(total_amount) = data["totalAmount"].as_f64() {
                ret.total_amount = total_amount
            }
            // app_notify_url
            if let Some(app_notify_url) = data["appNotifyUrl"].as_str() {
                ret.app_notify_url = app_notify_url.into();
            }
            let mut merchants: Vec<Merchant>  = vec![];
            if let Some(sub_orders) = data["subOrders"].as_array() {
                for o in sub_orders.into_iter() {
                    if let Ok(m) = serde_json::from_value::<Merchant>(o.clone()) {
                        merchants.push(m);
                    }
                }
            }
            ret.merchants = merchants;
        }
        return Ok(ret);
    }
    Err("mall order got failed.".into())
}

impl ExecSql<GetMallOrderInfoRequest> for GetMallOrderInfo {
    async fn handle_get(
        cfg_info: Extension<Arc<Config>>,
        params: Option<Query<GetMallOrderInfoRequest>>
    ) -> Result<Json<Value>, AppError> {
        let mut prms = GetMallOrderInfoRequest::default();
        if let Some(Query(prms_)) = params {
            prms = prms_;
        }
        let svr_url = format!("{}{}", cfg_info.order_info_mall_svr_url, &prms.order_id);
        let order_info= get_mall_order_info(&svr_url).await?;
        Ok(Json(json!({
            "success": true,
            "errMsg": "",
            "data": order_info
        })))
    }
}