use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use sea_orm::sea_query::Expr;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait,
    QueryFilter, QueryOrder, QuerySelect, TransactionTrait,
};
use std::collections::HashMap;

use crate::auth::AuthUser;
use crate::entities::{conversations, messages, products, users};
use crate::models::{
    ChatStarted, ChatSummary, ChatView, MessageView, MessagesQuery, NewOffer, OfferDecision,
    OfferState, SendMessage, UnreadCount,
};
use crate::rate_limit;
use std::time::Duration;

fn db_err<E>(_: E) -> StatusCode {
    StatusCode::INTERNAL_SERVER_ERROR
}

// the conversation, but only if this user is the buyer or the seller in it
async fn load_chat(
    conn: &DatabaseConnection,
    chat_id: i32,
    user_id: i32,
) -> Result<conversations::Model, StatusCode> {
    conversations::Entity::find_by_id(chat_id)
        .filter(
            Condition::any()
                .add(conversations::Column::BuyerId.eq(user_id))
                .add(conversations::Column::SellerId.eq(user_id)),
        )
        .one(conn)
        .await
        .map_err(db_err)?
        .ok_or(StatusCode::NOT_FOUND)
}

fn my_marker(chat: &conversations::Model, user_id: i32) -> i32 {
    if chat.seller_id == user_id {
        chat.seller_last_read
    } else {
        chat.buyer_last_read
    }
}

async fn unread_counts_in(
    conn: &DatabaseConnection,
    chats: &[conversations::Model],
    user_id: i32,
) -> Result<HashMap<i32, u64>, StatusCode> {
    if chats.is_empty() {
        return Ok(HashMap::new());
    }

    let unread_filter = chats.iter().fold(Condition::any(), |condition, chat| {
        condition.add(
            Condition::all()
                .add(messages::Column::ConversationId.eq(chat.id))
                .add(messages::Column::Id.gt(my_marker(chat, user_id)))
                .add(messages::Column::SenderId.ne(user_id)),
        )
    });

    let counts: Vec<(i32, i64)> = messages::Entity::find()
        .select_only()
        .column(messages::Column::ConversationId)
        .column_as(messages::Column::Id.count(), "unread_count")
        .filter(unread_filter)
        .group_by(messages::Column::ConversationId)
        .into_tuple()
        .all(conn)
        .await
        .map_err(db_err)?;

    counts
        .into_iter()
        .map(|(chat_id, count)| {
            u64::try_from(count)
                .map(|count| (chat_id, count))
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
        })
        .collect()
}

async fn latest_message_ids(
    conn: &DatabaseConnection,
    chat_ids: &[i32],
) -> Result<Vec<(i32, i32)>, StatusCode> {
    if chat_ids.is_empty() {
        return Ok(Vec::new());
    }

    messages::Entity::find()
        .select_only()
        .column(messages::Column::ConversationId)
        .column_as(messages::Column::Id.max(), "latest_id")
        .filter(messages::Column::ConversationId.is_in(chat_ids.to_vec()))
        .group_by(messages::Column::ConversationId)
        .into_tuple()
        .all(conn)
        .await
        .map_err(db_err)
}

pub async fn start_chat(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Path(product_id): Path<i32>,
) -> Result<Json<ChatStarted>, StatusCode> {
    let product = products::Entity::find_by_id(product_id)
        .one(&conn)
        .await
        .map_err(db_err)?
        .ok_or(StatusCode::NOT_FOUND)?;

    if product.seller_id == user_id {
        return Err(StatusCode::FORBIDDEN); // can't haggle with yourself
    }

    let existing = conversations::Entity::find()
        .filter(conversations::Column::ProductId.eq(product_id))
        .filter(conversations::Column::BuyerId.eq(user_id))
        .one(&conn)
        .await
        .map_err(db_err)?;

    let id = match existing {
        Some(c) => c.id,
        None => {
            conversations::ActiveModel {
                product_id: Set(product_id),
                buyer_id: Set(user_id),
                seller_id: Set(product.seller_id),
                ..Default::default()
            }
            .insert(&conn)
            .await
            .map_err(db_err)?
            .id
        }
    };

    Ok(Json(ChatStarted {
        conversation_id: id,
    }))
}

pub async fn get_chat(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Path(chat_id): Path<i32>,
    Query(q): Query<MessagesQuery>,
) -> Result<Json<ChatView>, StatusCode> {
    let chat = load_chat(&conn, chat_id, user_id).await?;
    let i_am_seller = chat.seller_id == user_id;
    let other_id = if i_am_seller {
        chat.buyer_id
    } else {
        chat.seller_id
    };

    let product = products::Entity::find_by_id(chat.product_id)
        .one(&conn)
        .await
        .map_err(db_err)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let other = users::Entity::find_by_id(other_id)
        .one(&conn)
        .await
        .map_err(db_err)?
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;

    let msgs: Vec<MessageView> = messages::Entity::find()
        .filter(messages::Column::ConversationId.eq(chat.id))
        .filter(messages::Column::Id.gt(q.after.unwrap_or(0)))
        .order_by_asc(messages::Column::Id)
        .limit(200)
        .all(&conn)
        .await
        .map_err(db_err)?
        .into_iter()
        .map(|m| MessageView {
            id: m.id,
            mine: m.sender_id == user_id,
            body: m.body,
            offer_price: m.offer_price,
            offer_status: m.offer_status,
            created_at: m.created_at.to_rfc3339(),
        })
        .collect();
    if let Some(last) = msgs.last() {
        if last.id > my_marker(&chat, user_id) {
            let mut am: conversations::ActiveModel = chat.clone().into();
            if i_am_seller {
                am.seller_last_read = Set(last.id);
            } else {
                am.buyer_last_read = Set(last.id);
            }
            am.update(&conn).await.map_err(db_err)?;
        }
    }
    let offers: Vec<OfferState> = messages::Entity::find()
        .filter(messages::Column::ConversationId.eq(chat.id))
        .filter(messages::Column::OfferPrice.is_not_null())
        .order_by_asc(messages::Column::Id)
        .all(&conn)
        .await
        .map_err(db_err)?
        .into_iter()
        .map(|m| OfferState {
            id: m.id,
            status: m.offer_status.unwrap_or_default(),
        })
        .collect();
    Ok(Json(ChatView {
        id: chat.id,
        product_id: product.id,
        product_name: product.name,
        product_price: product.price,
        agreed_price: chat.agreed_price,
        other_name: other.username,
        i_am_seller,
        messages: msgs,
        offers,
    }))
}

pub async fn send_message(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Path(chat_id): Path<i32>,
    Json(body): Json<SendMessage>,
) -> Result<StatusCode, StatusCode> {
    if !rate_limit::allow(user_id, "chat-message", 30, Duration::from_secs(60)) {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    let text = body.body.trim();
    if text.is_empty() || text.chars().count() > 1000 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let chat = load_chat(&conn, chat_id, user_id).await?;

    messages::ActiveModel {
        conversation_id: Set(chat.id),
        sender_id: Set(user_id),
        body: Set(text.to_string()),
        ..Default::default()
    }
    .insert(&conn)
    .await
    .map_err(db_err)?;

    Ok(StatusCode::CREATED)
}

pub async fn list_chats(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
) -> Result<Json<Vec<ChatSummary>>, StatusCode> {
    let chats = conversations::Entity::find()
        .filter(
            Condition::any()
                .add(conversations::Column::BuyerId.eq(user_id))
                .add(conversations::Column::SellerId.eq(user_id)),
        )
        .all(&conn)
        .await
        .map_err(db_err)?;

    if chats.is_empty() {
        return Ok(Json(Vec::new()));
    }

    let other_of = |c: &conversations::Model| {
        if c.seller_id == user_id {
            c.buyer_id
        } else {
            c.seller_id
        }
    };

    let chat_ids: Vec<i32> = chats.iter().map(|c| c.id).collect();
    let product_ids: Vec<i32> = chats.iter().map(|c| c.product_id).collect();
    let user_ids: Vec<i32> = chats.iter().map(other_of).collect();

    let products: HashMap<i32, String> = products::Entity::find()
        .filter(products::Column::Id.is_in(product_ids))
        .all(&conn)
        .await
        .map_err(db_err)?
        .into_iter()
        .map(|p| (p.id, p.name))
        .collect();
    let people: HashMap<i32, String> = users::Entity::find()
        .filter(users::Column::Id.is_in(user_ids))
        .all(&conn)
        .await
        .map_err(db_err)?
        .into_iter()
        .map(|u| (u.id, u.username))
        .collect();

    let latest_ids = latest_message_ids(&conn, &chat_ids).await?;
    let last_messages: HashMap<i32, messages::Model> = if latest_ids.is_empty() {
        HashMap::new()
    } else {
        messages::Entity::find()
            .filter(
                messages::Column::Id
                    .is_in(latest_ids.into_iter().map(|(_, id)| id).collect::<Vec<_>>()),
            )
            .all(&conn)
            .await
            .map_err(db_err)?
            .into_iter()
            .map(|m| (m.conversation_id, m))
            .collect()
    };
    let unread_by_chat = unread_counts_in(&conn, &chats, user_id).await?;

    let mut rows = Vec::with_capacity(chats.len());
    for chat in chats {
        let last = last_messages.get(&chat.id);
        let at = last.map(|m| m.created_at).unwrap_or(chat.created_at);
        let other_id = other_of(&chat);

        rows.push((
            at,
            ChatSummary {
                id: chat.id,
                product_id: chat.product_id,
                product_name: products.get(&chat.product_id).cloned().unwrap_or_default(),
                other_name: people.get(&other_id).cloned().unwrap_or_default(),
                last_message: last.map(|m| m.body.clone()),
                last_at: at.to_rfc3339(),
                unread: unread_by_chat.get(&chat.id).copied().unwrap_or_default(),
            },
        ));
    }

    rows.sort_by(|a, b| b.0.cmp(&a.0)); // newest activity first
    Ok(Json(rows.into_iter().map(|(_, summary)| summary).collect()))
}

pub async fn unread_count(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
) -> Result<Json<UnreadCount>, StatusCode> {
    let chats = conversations::Entity::find()
        .filter(
            Condition::any()
                .add(conversations::Column::BuyerId.eq(user_id))
                .add(conversations::Column::SellerId.eq(user_id)),
        )
        .all(&conn)
        .await
        .map_err(db_err)?;

    let unread_by_chat = unread_counts_in(&conn, &chats, user_id).await?;
    Ok(Json(UnreadCount {
        unread: unread_by_chat.values().copied().sum(),
    }))
}
fn commas(n: i64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out.chars().rev().collect()
}

pub async fn make_offer(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Path(chat_id): Path<i32>,
    Json(body): Json<NewOffer>,
) -> Result<StatusCode, StatusCode> {
    if !rate_limit::allow(user_id, "chat-offer", 10, Duration::from_secs(60)) {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    if body.price < 1 || body.price > 1_000_000_000 {
        return Err(StatusCode::BAD_REQUEST);
    }
    let chat = load_chat(&conn, chat_id, user_id).await?;
    let product = products::Entity::find_by_id(chat.product_id)
        .one(&conn)
        .await
        .map_err(db_err)?
        .ok_or(StatusCode::NOT_FOUND)?;
    if body.price >= product.price {
        return Err(StatusCode::BAD_REQUEST);
    }

    let txn = conn.begin().await.map_err(db_err)?;

    // a new offer replaces any pending one
    messages::Entity::update_many()
        .col_expr(messages::Column::OfferStatus, Expr::value("superseded"))
        .filter(messages::Column::ConversationId.eq(chat.id))
        .filter(messages::Column::OfferStatus.eq("pending"))
        .exec(&txn)
        .await
        .map_err(db_err)?;

    messages::ActiveModel {
        conversation_id: Set(chat.id),
        sender_id: Set(user_id),
        body: Set(format!("Offer: MWK {}", commas(body.price))),
        offer_price: Set(Some(body.price)),
        offer_status: Set(Some("pending".to_string())),
        ..Default::default()
    }
    .insert(&txn)
    .await
    .map_err(db_err)?;

    txn.commit().await.map_err(db_err)?;
    Ok(StatusCode::CREATED)
}

pub async fn decide_offer(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Path((chat_id, message_id)): Path<(i32, i32)>,
    Json(body): Json<OfferDecision>,
) -> Result<StatusCode, StatusCode> {
    if !rate_limit::allow(user_id, "offer-decision", 30, Duration::from_secs(60)) {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    if body.status != "accepted" && body.status != "declined" {
        return Err(StatusCode::BAD_REQUEST);
    }
    let chat = load_chat(&conn, chat_id, user_id).await?;

    let offer = messages::Entity::find_by_id(message_id)
        .filter(messages::Column::ConversationId.eq(chat.id))
        .filter(messages::Column::OfferPrice.is_not_null())
        .one(&conn)
        .await
        .map_err(db_err)?
        .ok_or(StatusCode::NOT_FOUND)?;

    if offer.sender_id == user_id {
        return Err(StatusCode::FORBIDDEN); // can't accept your own offer
    }
    if offer.offer_status.as_deref() != Some("pending") {
        return Err(StatusCode::CONFLICT); // already decided or replaced
    }
    let price = offer.offer_price.unwrap_or(0);
    let accepted = body.status == "accepted";
    if accepted {
        let product = products::Entity::find_by_id(chat.product_id)
            .one(&conn)
            .await
            .map_err(db_err)?
            .ok_or(StatusCode::NOT_FOUND)?;
        if price < 1 || price >= product.price {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    let txn = conn.begin().await.map_err(db_err)?;

    let offer_update = messages::Entity::update_many()
        .col_expr(
            messages::Column::OfferStatus,
            Expr::value(body.status.clone()),
        )
        .filter(messages::Column::Id.eq(message_id))
        .filter(messages::Column::ConversationId.eq(chat.id))
        .filter(messages::Column::OfferStatus.eq("pending"))
        .filter(messages::Column::OfferPrice.is_not_null())
        .exec(&txn)
        .await
        .map_err(db_err)?;
    if offer_update.rows_affected == 0 {
        return Err(StatusCode::CONFLICT);
    }

    if accepted {
        let conversation_update = conversations::Entity::update_many()
            .col_expr(conversations::Column::AgreedPrice, Expr::value(Some(price)))
            .filter(conversations::Column::Id.eq(chat.id))
            .exec(&txn)
            .await
            .map_err(db_err)?;
        if conversation_update.rows_affected == 0 {
            return Err(StatusCode::CONFLICT);
        }
    }

    let text = if accepted {
        format!("Accepted the offer. Agreed price: MWK {}.", commas(price))
    } else {
        format!("Declined the offer of MWK {}.", commas(price))
    };
    messages::ActiveModel {
        conversation_id: Set(chat.id),
        sender_id: Set(user_id),
        body: Set(text),
        ..Default::default()
    }
    .insert(&txn)
    .await
    .map_err(db_err)?;

    txn.commit().await.map_err(db_err)?;
    Ok(StatusCode::OK)
}
