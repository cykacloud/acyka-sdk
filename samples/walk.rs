use acyka::Acyka;

pub async fn walk(acyka: &Acyka) -> acyka::Result<()> {
    // show
    use futures_util::TryStreamExt;

    let mut dramas = acyka.catalog().genres(["Drama"]).min_score(8.0).stream();
    while let Some(anime) = dramas.try_next().await? {
        println!("{}", anime.name);
    }

    // or a page by hand: `next` goes back as `after`
    let page = acyka.catalog().genres(["Drama"]).first(20).await?;
    if let Some(next) = page.next {
        acyka
            .catalog()
            .genres(["Drama"])
            .first(20)
            .after(next)
            .await?;
    }
    // end
    Ok(())
}
