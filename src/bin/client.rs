use std::error::Error;

use futures_util::{SinkExt, StreamExt};
use http::Uri;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_websockets::{ClientBuilder, Message};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let uri = Uri::from_static("ws://127.0.0.1:8080");

    let (mut ws_stream, _) = ClientBuilder::from_uri(uri).connect().await?;

    println!("Connected to server.");
    println!("Type a message and press enter.");

    let stdin = BufReader::new(tokio::io::stdin());
    let mut lines = stdin.lines();

    loop {
        tokio::select! {
            incoming = ws_stream.next() => {
                match incoming {
                    Some(Ok(msg)) => {
                        if let Some(text) = msg.as_text() {
                            println!("From server: {text}");
                        }
                    }
                    Some(Err(err)) => return Err(err.into()),
                    None => return Ok(()),
                }
            }

            line = lines.next_line() => {
                match line? {
                    Some(text) => {
                        ws_stream.send(Message::text(text)).await?;
                    }
                    None => return Ok(()),
                }
            }
        }
    }
}
