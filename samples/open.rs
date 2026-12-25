// show
use acyka::Acyka;

#[tokio::main]
async fn main() -> acyka::Result<()> {
    let anime = Acyka::anonymous().anime().shikimori_id(52991).await?;
    println!("{} {:?}", anime.name, anime.episodes);
    Ok(())
}
// end
