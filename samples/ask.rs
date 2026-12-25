use acyka::Acyka;

pub async fn ask(acyka: &Acyka) -> acyka::Result<()> {
    // show
    use serde_json::{json, Value};

    let question = "query Watch($id: Int!) { anime(shikimoriId: $id) { name(lang: EN) episodes } }";
    let variables = acyka::Variables::from_iter([("id".to_owned(), json!(52991))]);
    let data: Value = acyka.ask(question, variables).await?;
    // end
    println!("{data}");
    Ok(())
}
