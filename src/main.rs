mod card;
use card::*;
use std::{
    fs::File,
    error::Error,
    io::Read, // read_to_file
    sync::Arc,
};
use serde::Deserialize;
use axum::{
    Extension,
    middleware,
    routing::{
        Router,
        get,
        post,
    }
};

mod auth;

#[derive(Deserialize, Debug, Default, Clone)]
pub struct Partner {
    hall_id: String,
    cashier_id: String,
    partner_id: String,
    partner_secret: String,
    #[serde(default)]
    access_token: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    port: u32,
    db_path: String,
    access_token_svr_url: String,
    user_info_svr_url: String,
    pay_price_svr_url: String,
    refund_svr_url: String,
    if_check_account: bool, // 是否在pay price的时候检查用户id跟mobile相匹配
    // partner_id: String,
    // partner_secret: String,
    order_info_mall_svr_url: String,
    notify_mall_svr_url: String,
    notify_key: String,
    // #[serde(default)]
    // access_token: String,

    news_center: Partner,
    puzhu_mc: Partner,
}

fn read_from_toml(f: String) -> Result<Config, Box<dyn Error+Send+Sync>> {
    let mut file = File::open(f)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;
    let config: Config = toml::from_str(&s)?;
    Ok(config)
}

async fn root() -> String {
    "hello, meal card!".into()
}

#[tokio::main]
async fn main() -> Result<(), AppError> {
    let mut conf = read_from_toml("config.toml".into())?;
    // if let Ok(access_token) = get_access_token(&conf.news_center, &conf.access_token_svr_url).await {
    //     conf.news_center.access_token = access_token;
    // }
    // if let Ok(access_token) = get_access_token(&conf.puzhu_mc, &conf.access_token_svr_url).await {
    //     conf.puzhu_mc.access_token = access_token;
    // }
    conf.news_center.access_token = get_access_token(
        &conf.news_center,
        &conf.access_token_svr_url
    ).await?;
    conf.puzhu_mc.access_token = get_access_token(
        &conf.puzhu_mc,
        &conf.access_token_svr_url
    ).await?;
    println!("{:?}", conf);

    let client = redis::Client::open(
        "redis://127.0.0.1"
    )?;

    let app = Router::new()
        .route("/refundOrder", get(refund_order::RefundOrder::handle_get))
        .route("/getOrderCnt", get(get_order_cnt::GetOrderCnt::handle_get))
        .route("/getOrderList", get(get_order_list::GetOrderList::handle_get))
        .route("/getOrderDetail", get(get_order_detail::GetOrderDetail::handle_get))
        .route("/notifyMall", get(notify_mall::NotifyMall::handle_get))
        .route_layer(
            middleware::from_fn_with_state(
                Arc::new(client.clone()),
                auth::auth_account
            )
        )
        .route("/", get(root))
        .route("/getAccessToken", get(get_access_token::GetAccessToken::handle_get))
        .route("/getUserInfo", get(get_user_info::GetUserInfo::handle_get))
        .route("/payPrice", post(pay_price::PayPrice::handle_post))
        .route("/getMallOrderInfo", get(get_mall_order_info::GetMallOrderInfo::handle_get))
        .route("/refundFailed", get(refund_failed::RefundFailed::handle_get))
        .layer(
            Extension(Arc::new(conf.clone()))
        );

    println!("0.0.0.0:{}", conf.port);
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", conf.port))
        .await?;
    axum::serve(listener, app)
        .await?;

    Ok(())
}
