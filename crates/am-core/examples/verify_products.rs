use am_core::product_releases::Product;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut failed = false;
    for product in [Product::Cli, Product::Desktop, Product::Ide] {
        let result: anyhow::Result<()> = async {
            let catalog = product.releases().await?;
            let release = catalog.first().unwrap();
            println!("Installing {product:?} {}", release.version);
            product.install(&release.version).await?;
            println!("Installed {product:?} {:?}", product.installed().await?);
            Ok(())
        }.await;
        if let Err(error) = result { eprintln!("{product:?} failed: {error:#}"); failed = true; }
    }
    anyhow::ensure!(!failed, "Product installation failed");
    Ok(())
}
