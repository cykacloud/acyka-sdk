use std::time::Duration;

pub fn pace(client_id: &str, client_secret: &str) {
    // show
    use acyka::{Acyka, Options};

    let acyka = Acyka::new(client_id, client_secret).options(Options {
        retries: 3,                        // 0 turns it off
        max_wait: Duration::from_secs(65), // a longer wait is a RateLimited instead
        ..Options::default()
    });
    println!("{:?} left this minute", acyka.pace().remaining);
    // end
}
