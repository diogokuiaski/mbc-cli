use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing::info;

mod api;
mod config;
mod error;
mod strategy;

use api::client::MercadoBitcoinClient;
use config::Config;
use strategy::{Signal, StrategyParams, TradingStrategy};

#[derive(Parser)]
#[command(name = "mbc-cli")]
#[command(about = "CLI tool for Mercado Bitcoin API access with trading strategy", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Get ticker information for a cryptocurrency
    Ticker {
        /// Market symbol (e.g., BTC-BRL, ETH-BRL)
        #[arg(value_name = "SYMBOL")]
        symbol: String,
    },
    /// Get order book for a cryptocurrency
    OrderBook {
        /// Market symbol (e.g., BTC-BRL, ETH-BRL)
        #[arg(value_name = "SYMBOL")]
        symbol: String,
    },
    /// Get recent trades for a cryptocurrency
    Trades {
        /// Market symbol (e.g., BTC-BRL, ETH-BRL)
        #[arg(value_name = "SYMBOL")]
        symbol: String,
    },
    /// Analyze cryptocurrency using trading strategy
    Analyze {
        /// Market symbol (e.g., BTC-BRL, ETH-BRL)
        #[arg(value_name = "SYMBOL")]
        symbol: String,
        /// Number of ticks to analyze
        #[arg(short, long, default_value = "5")]
        ticks: u32,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    dotenv::dotenv().ok();
    let config = Config::from_env();
    let client = MercadoBitcoinClient::new(config)?;

    let cli = Cli::parse();

    match cli.command {
        Commands::Ticker { symbol } => {
            info!("Fetching ticker for {}", symbol);
            let ticker = client.get_ticker(&symbol).await?;
            println!("{}", serde_json::to_string_pretty(&ticker)?);
        }
        Commands::OrderBook { symbol } => {
            info!("Fetching order book for {}", symbol);
            let orderbook = client.get_orderbook(&symbol).await?;
            println!("{}", serde_json::to_string_pretty(&orderbook)?);
        }
        Commands::Trades { symbol } => {
            info!("Fetching trades for {}", symbol);
            let trades = client.get_trades(&symbol, None).await?;
            println!("{}", serde_json::to_string_pretty(&trades)?);
        }
        Commands::Analyze { symbol, ticks } => {
            info!("Analyzing {} with trading strategy", symbol);
            analyze_with_strategy(&client, &symbol, ticks).await?;
        }
    }

    Ok(())
}

async fn analyze_with_strategy(
    client: &MercadoBitcoinClient,
    symbol: &str,
    num_ticks: u32,
) -> Result<()> {
    let mut strategy = TradingStrategy::new(StrategyParams::default());
    let mut signals = Vec::new();

    println!("\n📊 Analyzing {} with trading strategy...\n", symbol);
    println!("Fetching {} ticks for analysis...", num_ticks);

    for i in 0..num_ticks {
        let ticker = client.get_ticker(symbol).await?;
        let price = ticker.last.parse::<f64>().unwrap_or(0.0);

        let signal = strategy.analyze(price);
        signals.push(signal);

        let rsi = strategy.get_rsi();

        println!(
            "  Tick {}: Price: {:.2} | RSI: {:.2} | Signal: {:?}",
            i + 1,
            price,
            rsi,
            signal
        );

        if i < num_ticks - 1 {
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        }
    }

    // Print analysis summary
    println!("\n📈 Analysis Summary:");
    println!("===================");

    let buy_count = signals.iter().filter(|s| **s == Signal::Buy).count();
    let sell_count = signals.iter().filter(|s| **s == Signal::Sell).count();
    let hold_count = signals.iter().filter(|s| **s == Signal::Hold).count();

    println!("Buy Signals:  {}", buy_count);
    println!("Sell Signals: {}", sell_count);
    println!("Hold Signals: {}", hold_count);

    // Final recommendation
    if buy_count > sell_count {
        println!("\n🟢 RECOMMENDATION: BULLISH - Consider buying");
    } else if sell_count > buy_count {
        println!("\n🔴 RECOMMENDATION: BEARISH - Consider selling");
    } else {
        println!("\n⚪ RECOMMENDATION: NEUTRAL - Hold current position");
    }

    println!("\nDisclaimer: This is for educational purposes only. Not financial advice!");

    Ok(())
}
