use cyb_dex::{CybDexEvent, CybDexRuntime};
fn main() {
    let Some(query) = std::env::args().nth(1) else {
        println!("Usage: cargo run --example demo -- TOKEN_OR_SOLANA_MINT");
        return;
    };
    let runtime = CybDexRuntime::new();
    runtime.search(query).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(12);
    while std::time::Instant::now() < deadline {
        for event in runtime.poll() {
            match event {
                CybDexEvent::SearchResults(pairs) => {
                    for pair in pairs {
                        println!("{} {:?}", pair.pair_address, pair.price_usd);
                    }
                    return;
                }
                CybDexEvent::Error(error) => {
                    eprintln!("{error}");
                    std::process::exit(1);
                }
                _ => {}
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    eprintln!("market worker timed out");
    std::process::exit(1);
}
