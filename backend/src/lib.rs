use worker::*;
use serde::{Serialize, Deserialize};

// 1. นิยามโครงสร้างข้อมูลให้ตรงกับ Column ที่ Select มา
#[derive(Serialize, Deserialize, Debug)]
struct Comment {
    author: String,
}

#[event(fetch)]
async fn main(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let router = Router::new();

    router
        .get_async("/data", |_, ctx| async move {
            // 2. ดึงการเชื่อมต่อ D1 จาก Environment
            let d1 = match ctx.env.d1("DB") {
                Ok(db) => db,
                Err(_) => return Response::error("Database binding 'DB' not found", 500),
            };

            // 3. เตรียมคำสั่ง SQL
            let statement = d1.prepare("SELECT author FROM comments");
            
            // 4. Execute และจัดการผลลัพธ์
            match statement.all().await {
                Ok(result) => {
                    // ดึงข้อมูลออกมาในรูปแบบ Vec<Comment>
                    match result.results::<Comment>() {
                        Ok(comments) => Response::from_json(&comments),
                        Err(e) => Response::error(format!("Serialization Error: {}", e), 500),
                    }
                },
                Err(e) => Response::error(format!("D1 Query Error: {}", e), 500),
            }
        })
        .run(req, env)
        .await
}