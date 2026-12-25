use acyka::Tokens;

fn save(_: &Tokens) {}

pub async fn person(client_id: &str, client_secret: &str, tokens: Tokens) -> acyka::Result<()> {
    // show
    use acyka::{Acyka, UserToken};

    let auth = UserToken::new(client_id, tokens)
        .secret(client_secret)
        .keep(save);
    let theirs = Acyka::with(auth);

    let me = theirs.viewer().await?;
    let anime = theirs.anime().shikimori_id(52991).await?;

    theirs.set_status(&anime.id, "WATCHING").await?;
    theirs.set_progress(&anime.id, 4).await?;
    theirs.rate(&anime.id, 9).await?;
    // end
    println!("{}", me.nickname);
    Ok(())
}
