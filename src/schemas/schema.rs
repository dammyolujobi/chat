use std::time::SystemTime;
use uuid::Uuid;
use diesel::prelude::*;

diesel::table! {
    messages(id) {
        id-> Uuid,
        conversation_id->Uuid,
        sender_id -> Uuid,
        conversation-> Text,
        sent_at->Timestamp,
        read_at->Timestamp,
    }
}

diesel::table! {
    users(id) {
        id->Uuid,
        username->Text,
        email->Text,
        password->Text,
        created_at->Timestamp
    }
}


#[derive(Queryable,Selectable,Insertable)]
#[diesel(table_name = users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct User {
    id:Uuid,
    username:String,
    email:String,
    password:String,
    created_at:SystemTime
}

enum GroupType {
    Direct,
    Group
}
pub struct _Conversations {
    id: Uuid,
    created_at:SystemTime,
    group_type:GroupType,   
}

#[derive(Queryable,Selectable)]
#[diesel(table_name= messages)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Message {
    id: Uuid,
    conversation_id: Uuid,
    sender_id:Uuid,
    conversation: String,
    sent_at:SystemTime,
    read_at: SystemTime
}

pub struct ConversationParticipants {
    conversation_id: Uuid,
    user_id:Uuid,
    joined_at:SystemTime
}

#[derive(Insertable)]
#[diesel(table_name = messages)]
pub struct NewMessage<'a> {
    pub conversation_id: Uuid,
    pub conversation: &'a str,
    pub sender_id:Uuid
}


