use acyka::Acyka;

pub async fn refusals(theirs: &Acyka) {
    // show
    use acyka::Error;

    match theirs.list("abc").await {
        Ok(list) => println!("{} anime", list.size),
        Err(Error::NotFound(_)) => println!("no such list, or it is not theirs to see"),
        Err(err @ Error::MissingScope(_)) => println!("ask them again, with {:?}", err.scope()),
        Err(err) => println!("{err}, see {:?}", err.docs()),
    }
    // end
}
