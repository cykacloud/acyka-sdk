// show
use acyka::Acyka;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let acyka = Acyka::new(std::env::var("ACYKA_ID")?, std::env::var("ACYKA_SECRET")?);

    let anime = acyka.anime().shikimori_id(52991).await?;
    println!("{} {:?} {:?}", anime.name, anime.year, anime.score.value);
    Ok(())
}
// end
