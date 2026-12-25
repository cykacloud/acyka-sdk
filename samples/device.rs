pub async fn device(client_id: &str) -> acyka::Result<()> {
    // show
    use acyka::auth::{await_device, start_device, Endpoints};
    use acyka::{Acyka, UserToken};

    let acyka = Endpoints::default();
    let started = start_device(client_id, None, &["profile", "lists:read"], &acyka).await?;
    println!(
        "open {} and type {}",
        started.verification_uri, started.user_code
    );

    let code = &started.device_code;
    let tokens = await_device(client_id, None, code, started.interval, &acyka).await?;
    let theirs = Acyka::with(UserToken::new(client_id, tokens));
    // end
    println!("{}", theirs.viewer().await?.nickname);
    Ok(())
}
