use app::http::handlers::welcome;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) -> laravel::Result<()> {
    app.get(route!(welcome::show)?).await.assert_ok();

    Ok(())
}
