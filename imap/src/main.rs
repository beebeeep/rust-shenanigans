use std::{
    env,
    error::Error,
    num::NonZero,
    rc::Rc,
    sync::{Arc, atomic::AtomicBool},
    time::Duration,
};

use io_imap::{
    client::{
        ImapClient, ImapClientStd, ImapClientStdConnectOptions, ImapMailboxWatchStreamOptions,
    },
    rfc3501::{
        fetch::ImapMessageFetchOptions, login::ImapLoginOptions, select::ImapMailboxSelectOptions,
    },
    types::{
        command::SelectParameter,
        core::VecN,
        extensions::enable::CapabilityEnable,
        fetch::{MacroOrMessageDataItemNames, MessageDataItem, MessageDataItemName},
        mailbox::{ListMailbox, Mailbox},
        sequence::SequenceSet,
    },
    watch::{ImapMailboxWatch, ImapMailboxWatchOptions},
};
use url::Url;

fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();
    let args: Vec<String> = std::env::args().collect();

    let url = "imap://miga.me.uk:143";
    let url = Url::parse(&url)?;

    let mut opts = ImapClientStdConnectOptions::default();
    opts.session.starttls = true;
    let (mut client, capabilities) = ImapClientStd::connect(&url, opts)?;

    client.login("me", &env::var("PASS")?, ImapLoginOptions::default())?;
    println!(
        "{:?}",
        client.enable(VecN::from([CapabilityEnable::try_from("QRESYNC")?]))?
    );

    let mailbox = Mailbox::Inbox;
    let m = client.select(mailbox, ImapMailboxSelectOptions::default())?;

    println!(
        "uidvalidity {} highest mod seq {}",
        m.uid_validity.unwrap(),
        m.highest_mod_seq.unwrap()
    );
    let uidvalidity = m.uid_validity.unwrap();
    let hi_modseq: u64 = args[1].parse()?;

    println!("==================================");
    let m = client.select(
        Mailbox::Inbox,
        ImapMailboxSelectOptions {
            parameters: vec![SelectParameter::QResync {
                uid_validity: uidvalidity,
                mod_sequence_value: NonZero::try_from(hi_modseq)?,
                known_uids: None,
                seq_match_data: None,
            }],
        },
    )?;
    for v in &m.vanished_earlier {
        println!("Vanished: {:?}", v);
    }
    for v in m.changed {
        println!("Changed: {:?}", v);
    }

    // fetch_all(client)?;

    let watch = client.watch_mailbox(
        Mailbox::Inbox,
        &[],
        ImapMailboxWatchStreamOptions {
            idle_timeout: Some(Duration::from_secs(10)),
            ..Default::default()
        },
    )?;

    for ev in watch {
        let ev = ev?;
        println!("event: {ev:?}");
    }

    Ok(())
}

fn fetch_all(mut client: ImapClientStd) -> Result<(), Box<dyn Error + 'static>> {
    let fetches = client.fetch(
        "1:*".try_into().unwrap(),
        (vec![MessageDataItemName::Flags]).into(),
        ImapMessageFetchOptions {
            uid: true,
            ..Default::default()
        },
    )?;
    Ok(for (non_zero, vec_n) in fetches {
        // println!("{non_zero} -> {vec_n:?}");
        let Some(MessageDataItem::Uid(uid)) = vec_n.into_iter().next() else {
            return Ok(());
        };
        for (_, items) in client.fetch(
            format!("{uid}").as_str().try_into()?,
            vec![
                MessageDataItemName::Flags,
                MessageDataItemName::InternalDate,
                MessageDataItemName::BodyExt {
                    section: None,
                    partial: None,
                    peek: true,
                },
            ]
            .into(),
            ImapMessageFetchOptions {
                uid: true,
                ..Default::default()
            },
        )? {
            println!("{items:?}");
            let mut items = items.into_iter();
            let (
                Some(MessageDataItem::Uid(uid)),
                Some(MessageDataItem::Flags(flags)),
                Some(MessageDataItem::InternalDate(idate)),
                Some(MessageDataItem::BodyExt {
                    section,
                    origin,
                    data,
                }),
            ) = (items.next(), items.next(), items.next(), items.next())
            else {
                println!("err");
                return Ok(());
            };
            println!("{section:?} {origin:?}");
            let body = data.0.unwrap();
            match body {
                io_imap::types::core::IString::Literal(literal) => {
                    println!("literal {}", literal.data().len());
                    println!(
                        "----- LITERAL -------\n{}\n-----------------",
                        String::from_utf8_lossy(literal.data())
                    );
                }
                io_imap::types::core::IString::Quoted(quoted) => {
                    println!("quoted {}", quoted.inner().len())
                }
                io_imap::types::core::IString::QuotedUtf8(quoted_utf8) => {
                    println!("quotedutf8 {}", quoted_utf8.0.len())
                }
            }
        }
    })
}
