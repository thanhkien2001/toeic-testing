use laravel::console::{Console, command};

/// Seed the demo TOEIC 2026 test and default Admin account...
#[command("toeic:seed")]
async fn seed_demo(console: &mut Console) -> laravel::Result<()> {
    crate::seeders::run().await?;
    console.line("Đã nạp dữ liệu mẫu BảnThi TOEIC thành công.");
    Ok(())
}
