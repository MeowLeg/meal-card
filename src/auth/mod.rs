use axum::{
    extract::{
        Request,
        State,
    },
    http::StatusCode,
    middleware::Next,
    response::Response,
};
// use http::header::HeaderName;
use redis::{
    AsyncCommands,
    Client,
};
use std::sync::Arc;

pub async fn auth_account(State(client): State<Arc<Client>>, req: Request, next: Next) -> Result<Response, StatusCode> {
    // 在header里有两个参数非别是account和sessionid
    // account用于到redsi中获取值，然后与sessionid比对是否一致
    // 不然则返回401未授权
    let auth_header = req.headers();
    let header_account = auth_header.get(
        "account"
    )
    .and_then(|header| header.to_str().ok());
    let header_session_id = auth_header.get(
        "sessionid"
    ).and_then(|header| header.to_str().ok());

    if let Some(account_id) = header_account {
        if let Some(session_id) = header_session_id {
            // let mut con = client.get_async_connection().await.unwrap();
            let mut con = client.get_multiplexed_async_connection().await.unwrap();
            let session_id_r: String = con.get(account_id).await.unwrap_or("".into());
            if session_id_r != String::from("") && session_id == session_id_r {
                return Ok(next.run(req).await)
            }
        }
    }
    Err(StatusCode::UNAUTHORIZED)
}
