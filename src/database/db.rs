pub async fn create_pool(){
    let database_url = std::env::var("DATABASE_URL").expect("Failed to connect to db");

    let pool = sqlx::PgPool::connect(&database_url).await.expect("Error");

    sqlx::migrate!(".\\migrations").run(&pool).await.expect("Failed to run");
}