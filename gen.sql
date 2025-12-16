create table if not exists mealOrder(
    id integer primary key autoincrement,
    -- orderNo text unique,
    outOrderNo text unique,
    price float not null default 0,
    accountId text not null default '',
    username text not null default '',
    mobile text not null default '',
    state integer not null default 0, -- 0: not pay; 1 payed; -1 cancelled; 2 notified
    logtime text not null default
        (strftime('%Y-%m-%d %H:%M:%S', datetime('now', 'localtime'))),
    updatetime text not null default
        (strftime('%Y-%m-%d %H:%M:%S', datetime('now', 'localtime')))
);

create table if not exists subOrder (
    id integer primary key autoincrement,
    orderNo text unique,
    outOrderNo text not null default '',
    outSubOrderNo text not null default '',
    merchantId text not null default '',
    merchantName text not null default '',
    good text not null default '', -- 商品名
    price float not null default 0, -- 后来加的，用于退款
    state integer not null default 0, -- 0: not pay; 1 payed; -1 cancelled
    logtime text not null default
        (strftime('%Y-%m-%d %H:%M:%S', datetime('now', 'localtime'))),
    updatetime text not null default
        (strftime('%Y-%m-%d %H:%M:%S', datetime('now', 'localtime'))),
    unique(outOrderNo, outSubOrderNo)
);

-- create table if not exists good (
--     id integer primary key autoincrement,
--     outOrderNo text not null default '', -- 后来加的，用于跟sub一起唯一
--     outSubOrderNo text not null default '',
--     name text not null default '',
--     pic text not null default '',
--     price float not null default 0,
--     number integer not null default 0,
--     createtime text not null default '',
--     logtime text not null default
--         (strftime('%Y-%m-%d %H:%M:%S', datetime('now', 'localtime')))
-- );

create table if not exists failedSubOrder (
    id integer primary key autoincrement,
    accountId text not null default '',
    username text not null default '',
    mobile text not null default '',
    orderNo text unique,
    outOrderNo text not null default '',
    outSubOrderNo text not null default '',
    price float not null default 0,
    state integer not null default 0, -- 0: not refund, 1 refunded
    logtime text not null default
        (strftime('%Y-%m-%d %H:%M:%S', datetime('now', 'localtime'))),
    updatetime text not null default
        (strftime('%Y-%m-%d %H:%M:%S', datetime('now', 'localtime')))
);

-- alter table subOrder add column price float not null default 0;
-- alter table subOrder add column orderNo text not null default '';

{
    "partnerId": "zjzscmjt02"
    "accessToken": "1d5d2fb8a365341379aa49eda7c486de",
    "bizData": {
        "cardNo": "0426445583",
        "cashierId": "76232",
        "deviceNo": "",
        "diningHallId": "28134",
        "groupTag": "0",
        "outTradeNo": "37X80922245825502648564855_37X817460",
        "payPassword": "",
        "payTime": "",
        "payType": "2",
        "price": "0.10",
        "source": "0",
        "userId": "10990323"
    },
}