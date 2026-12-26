// SPDX-License-Identifier: GPL-3.0-only

//! A session in a made-up world between two terminals or two machines.
//!
//! ```text
//! cargo run -p nvsim-link --example session -- host [--port 4000] [address of this machine]...
//! cargo run -p nvsim-link --example session -- join
//! ```
//!
//! The host writes a code, and the other one asks for it. Both then write the hash of the world every two seconds of the
//! game. The same tick has the same hash on every machine. The session is over after a minute, or when the host ends.

use std::error::Error;
use std::net::{IpAddr, Ipv4Addr};
use std::thread::sleep;
use std::time::{Duration, Instant};

use nvbase_digest::Sha256;
use nvdata_testkit::rng::Rng;
use nvsim_coop::{
    CharacterId, Host, HostSetup, JoinSetup, PlayedGame, PluginPin, Session, SessionEvent,
};
use nvsim_core::{Precision, Tick};
use nvsim_game::{Command, Simulation};
use nvsim_link::{Code, UdpTransport};
use nvsim_testkit::{Replay, id, systems};
use nvsim_world::WorldCommand;
use nvsim_world::commands::move_;

/// How long a frame of this program takes.
const FRAME: Duration = Duration::from_millis(8);

/// How long the session goes on.
const SESSION: Duration = Duration::from_mins(1);

/// After how many ticks the hash is written.
const HASH_EVERY: u64 = 120;

/// What this program plays. It makes the world itself, so every copy of it has the same plugins and nothing is read.
fn played(game: &Simulation) -> PlayedGame {
    let plugins = game.keys().order().iter().map(|name| PluginPin {
        name: name.clone(),
        file: Sha256::of(b"made up"),
    });
    PlayedGame {
        game: "A made-up world".to_owned(),
        plugins: plugins.collect(),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1);
    let game = Replay::from_seed(7).start(systems(None));
    let played = played(&game);
    let (session, link) = match arguments.next().as_deref() {
        Some("host") => {
            let (port, addresses) = where_to_listen(arguments)?;
            let (link, invite) = UdpTransport::host(port)?;
            println!("port {} (UDP), and this code:", invite.port());
            println!("{}", invite.code(&addresses)?.to_text());
            let host = Host::new(game, HostSetup::new(played));
            (Session::Host(Box::new(host)), link)
        }
        Some("join") => {
            println!("the code of the host:");
            let mut text = String::new();
            std::io::stdin().read_line(&mut text)?;
            let link = UdpTransport::join(&Code::read(&text)?)?;
            // Two players cannot have the same character, and this program keeps none.
            let character = CharacterId(std::process::id().into());
            let setup = JoinSetup::new(character, played);
            let session = Session::join(game, UdpTransport::HOST, setup);
            (session, link)
        }
        _ => return Err("say `host [--port 4000] [address]...` or `join`".into()),
    };
    play(session, link);
    Ok(())
}

/// The port and the addresses that the host names. Without an address the session is for this machine only.
fn where_to_listen(
    mut arguments: impl Iterator<Item = String>,
) -> Result<(u16, Vec<IpAddr>), Box<dyn Error>> {
    let mut port = 0;
    let mut addresses = Vec::new();
    while let Some(argument) = arguments.next() {
        if argument == "--port" {
            port = arguments.next().ok_or("--port needs a number")?.parse()?;
        } else {
            addresses.push(argument.parse()?);
        }
    }
    if addresses.is_empty() {
        addresses.push(Ipv4Addr::LOCALHOST.into());
    }
    Ok((port, addresses))
}

fn play(mut session: Session, mut link: UdpTransport) {
    let started = Instant::now();
    let mut rng = Rng::new(u64::from(std::process::id()));
    let mut written = Tick(0);
    let mut is_over = false;
    while !is_over {
        let now = started.elapsed();
        let mut said = session.poll(now, &mut link);
        if now > SESSION {
            said.extend(session.leave(&mut link));
        }
        for event in said {
            match event {
                SessionEvent::Offered(_) => session.accept(&mut link),
                SessionEvent::Joined(peer) => println!("player {} is here", peer.0),
                SessionEvent::Left(peer, why) => println!("player {} is gone: {why}", peer.0),
                SessionEvent::Repaired(repair) => println!("{repair}"),
                SessionEvent::Refused(reasons) => {
                    for reason in reasons {
                        println!("the host does not let this machine in: {reason}");
                    }
                    is_over = true;
                }
                SessionEvent::Over(why) => {
                    match link.ended() {
                        Some(ended) => println!("the session is over: {ended}"),
                        None => println!("the session is over: {why}"),
                    }
                    is_over = true;
                }
                SessionEvent::Answered { .. } => {}
            }
        }
        if rng.below(100) == 0 {
            // Whoever does not play yet cannot.
            let _ = session.send(&a_command(&mut rng));
        }
        // A machine that catches up makes several ticks in a frame and can leave one of these out.
        let world = session.simulation().sim().world();
        if world.tick() != written && world.tick().0.is_multiple_of(HASH_EVERY) {
            written = world.tick();
            println!("tick {:>5}  {}", written.0, world.hash(Precision::Exact));
        }
        sleep(FRAME);
    }
    // The goodbye is still on its way.
    while link.is_closing() {
        nvsim_net::Transport::poll(&mut link);
        sleep(FRAME);
    }
}

/// Moves one of the references of the made-up world.
fn a_command(rng: &mut Rng) -> Command {
    let to = [(); 3].map(|()| f32::from(u16::try_from(rng.below(4096)).unwrap_or(0)) - 2048.0);
    let reference = id(0, 0x10 + rng.below(12));
    WorldCommand::from(move_::Command { reference, to }).into()
}
