// show
use acyka::webhooks::verify;
use acyka::Event;

/// `body` is the bytes as they came, before any parsing; `signature` is the
/// `X-Acyka-Signature` header.
pub fn receive(body: &[u8], signature: Option<&str>, secret: &str) -> u16 {
    let Ok(delivery) = verify(body, signature, secret) else {
        return 400;
    };
    if let Event::EpisodeAired(aired) = delivery.event {
        println!("episode {} of {}", aired.episode, aired.shikimori_id);
    }
    204
}
// end
