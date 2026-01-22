use worker::*;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
struct TestRecord {
    test: i32
}

#[event(fetch)]
async fn main(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let router = Router::new();

    router
        .get_async("/data", |_, ctx| async move {
            let d1 = ctx.env.d1("DB")?; // ตอนนี้จะใช้งานได้แล้วหลังแก้ Cargo.toml
            let statement = d1.prepare("SELECT 1 as test");
            
            // ระบุ Type ให้ผลลัพธ์ (สมมติว่าเป็น Vec ของโครงสร้างที่เรานิยาม)
            let result: Vec<TestRecord> = statement.all().await?.results()?;
            
            Response::from_json(&result)
        })
        .run(req, env)
        .await
}