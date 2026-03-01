use diesel::{PgConnection, RunQueryDsl};
use crate::schemas::schema::users::dsl::users;
use crate::{schemas::schema::User};


pub fn create_user(conn: &mut PgConnection,new_user:User)->User{
    diesel::insert_into(users)
    .values(&new_user)
    .get_result(conn)
    .expect("Error Creating New Users")
}

