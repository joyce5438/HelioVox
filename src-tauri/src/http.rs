use std::sync::OnceLock;
use std::time::Duration;

static SHARED_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
static LONG_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

/// Shared HTTP/2 keep-alive client for standard API & sound library requests (25s timeout).
pub fn client() -> &'static reqwest::Client {
    SHARED_CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(25))
            .pool_max_idle_per_host(8)
            .build()
            .unwrap_or_else(|_| reqwest::Client::new())
    })
}

/// Shared HTTP/2 keep-alive client for long-running AI generation (Gemini TTS / Lyria Music, 180s timeout).
pub fn long_client() -> &'static reqwest::Client {
    LONG_CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(180))
            .pool_max_idle_per_host(4)
            .build()
            .unwrap_or_else(|_| reqwest::Client::new())
    })
}
