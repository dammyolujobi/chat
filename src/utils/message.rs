use diesel::{prelude::*};
use uuid::Uuid;
use crate::schemas::schema::messages::sent_at;
use crate::schemas::schema::{Message, NewMessage, messages::conversation_id};
use crate::schemas::schema::messages::dsl::messages;

pub fn create_message(conn: &mut PgConnection, new_msg: NewMessage)-> Message{
    diesel::insert_into(messages)
    .values(&new_msg)
    .get_result(conn)
    .expect("Error Saving Message")
}

pub fn get_message(conn: &mut PgConnection,conv_id:Uuid)-> Vec<Message>{
    messages
        .filter(conversation_id.eq(conv_id))
        .order(sent_at.asc())
        .load::<Message>(conn)
        .expect("Error")
}

