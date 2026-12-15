use rapid_wallet_core as rw;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signer::Signer;
use std::io::{self, Write};
use std::str::FromStr;

fn get_network(args: &[String]) -> rw::network::Network {
    args.iter()
        .position(|a| a == "--network" || a == "-n")
        .and_then(|i| args.get(i + 1))
        .map(|n| rw::network::Network::from_str(n))
        .unwrap_or_default()
}

fn read_password() -> String {
    print!("Password: ");
    io::stdout().flush().unwrap();
    let mut pw = String::new();
    io::stdin().read_line(&mut pw).unwrap();
    pw.trim().to_string()
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("create") => cmd_create(&args),
        Some("import") => cmd_import(&args),
        Some("balance") => cmd_balance(&args).await,
        Some("portfolio") => cmd_portfolio(&args).await,
        Some("send") => cmd_send(&args).await,
        _ => print_usage(),
    }
}

fn cmd_create(args: &[String]) {
    let mode = args.get(2).map(|s| s.as_str()).unwrap_or("random");
    match mode {
        "random" | "mnemonic" => {
            let words: u8 = args.get(3).and_then(|w| w.parse().ok()).unwrap_or(12);
            let (keypair, phrase) = rw::create_random_mnemonic(words).unwrap();
            let pw = read_password();
            let blob = rw::encrypt_keypair(&keypair, &pw).unwrap();
            std::fs::write("wallet.enc", &blob).unwrap();
            println!("Type:     BIP-39 Mnemonic ({} words)", words);
            println!("Address:  {}", keypair.pubkey());
            println!("Mnemonic: {}", phrase);
            println!("\nWallet saved to wallet.enc");
            println!("SAVE THESE WORDS. This IS your wallet.");
        }
        "pk" => {
            let key = args.get(3).expect("Usage: create pk <base58-key>");
            let bytes = bs58::decode(key).into_vec().expect("Invalid base58");
            let kp = rw::create_from_private_key(&bytes).unwrap();
            let pw = read_password();
            let blob = rw::encrypt_keypair(&kp, &pw).unwrap();
            std::fs::write("wallet.enc", &blob).unwrap();
            println!("Type:    Direct Private Key");
            println!("Address: {}", kp.pubkey());
            println!("\nWallet saved to wallet.enc");
        }
        _ => println!("Modes: random [12|24], pk <base58-key>"),
    }
}

fn cmd_import(args: &[String]) {
    let mode = args.get(2).map(|s| s.as_str()).unwrap_or("mnemonic");
    match mode {
        "mnemonic" => {
            let phrase = args.get(3).expect("words");
            let kp = rw::import_from_mnemonic(phrase).unwrap();
            println!("Address: {}", kp.pubkey());
            print!("Save as wallet.enc? Set password: ");
            io::stdout().flush().unwrap();
            let pw = read_password();
            let blob = rw::encrypt_keypair(&kp, &pw).unwrap();
            std::fs::write("wallet.enc", &blob).unwrap();
            println!("Saved to wallet.enc");
        }
        "seed" => {
            let h = args.get(3).expect("hex seed");
            let seed = hex::decode(h).expect("invalid hex");
            let kp = rw::import_from_seed(&seed).unwrap();
            println!("Address: {}", kp.pubkey());
        }
        "pk" => {
            let key = args.get(3).expect("base58 key");
            let kp = rw::import_from_private_key(key).unwrap();
            println!("Address: {}", kp.pubkey());
        }
        _ => println!("Modes: mnemonic <words>, seed <hex>, pk <base58-key>"),
    }
}

async fn cmd_balance(args: &[String]) {
    let addr = parse_addr(args, 2);
    let net = get_network(args);
    let rpc = net.rpc_url();
    println!("Network: {}", net.name());
    let sol = rw::rpc::get_sol_balance(&rpc, &addr).await.unwrap();
    println!("{:.6} SOL", sol);
}

async fn cmd_portfolio(args: &[String]) {
    let addr = parse_addr(args, 2);
    let net = get_network(args);
    let rpc = net.rpc_url();
    println!("Network: {}", net.name());
    let (sol, sol_usd, tokens) = rw::rpc::get_all_balances(&rpc, &addr).await.unwrap();
    println!("SOL:  {:.6} SOL  (${:.2})", sol, sol_usd);
    for t in &tokens {
        let s = if t.mint.len() > 8 {
            &t.mint[..8]
        } else {
            &t.mint
        };
        println!("{}: {:.4}  (${:.2})", s, t.amount, t.value_usd);
    }
    println!(
        "Total: ${:.2}",
        rw::rpc::get_portfolio_value(&rpc, &addr).await.unwrap()
    );
}

async fn cmd_send(args: &[String]) {
    let amount: f64 = args.get(2).expect("amount").parse().unwrap();
    let to = parse_addr(args, 3);
    let net = get_network(args);
    let rpc = net.rpc_url();
    let pw = read_password();
    let blob = std::fs::read("wallet.enc").expect("wallet.enc not found");
    let mut session = rw::unlock(&blob, &pw).unwrap();
    println!("Network: {}", net.name());
    println!("Sending {} SOL to {}...", amount, to);
    let sig = rw::transactions::send_sol(&session, &rpc, &to, amount, None)
        .await
        .unwrap();
    println!("Sent! {}", sig);
    rw::lock(&mut session);
}

fn parse_addr(args: &[String], i: usize) -> Pubkey {
    Pubkey::from_str(&args[i]).expect("Invalid address")
}

fn print_usage() {
    println!("Rapid Wallet CLI\n");
    println!("NETWORK: --network devnet|mainnet  (default: devnet)");
    println!("  Or set HELIUS_API_KEY or SOLANA_RPC_URL in .env\n");
    println!("CREATE:");
    println!("  create random [12|24]");
    println!("  create pk <base58-key>\n");
    println!("IMPORT:");
    println!("  import mnemonic <words>");
    println!("  import seed <hex>");
    println!("  import pk <base58-key>\n");
    println!("VIEW:");
    println!("  balance <addr> --network mainnet");
    println!("  portfolio <addr> -n mainnet\n");
    println!("SEND:");
    println!("  send <amount> <addr> -n mainnet");
}
