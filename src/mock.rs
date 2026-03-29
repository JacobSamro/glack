use crate::types::*;

pub fn mock_channels() -> Vec<Channel> {
    vec![
        Channel { id: "C001".into(), name: "general".into(), is_im: false, is_private: false, topic: None },
        Channel { id: "C002".into(), name: "random".into(), is_im: false, is_private: false, topic: None },
        Channel { id: "C003".into(), name: "engineering".into(), is_im: false, is_private: false, topic: None },
        Channel { id: "C004".into(), name: "design".into(), is_im: false, is_private: false, topic: None },
    ]
}

pub fn mock_direct_messages() -> Vec<DirectMessage> {
    vec![
        DirectMessage {
            channel_id: "D001".into(),
            user: User { id: "U002".into(), name: "bob".into(), display_name: "Bob Smith".into(), avatar_url: None, is_bot: false },
            is_online: true,
            unread_count: 2,
        },
        DirectMessage {
            channel_id: "D002".into(),
            user: User { id: "U003".into(), name: "charlie".into(), display_name: "Charlie Brown".into(), avatar_url: None, is_bot: false },
            is_online: true,
            unread_count: 0,
        },
        DirectMessage {
            channel_id: "D003".into(),
            user: User { id: "U004".into(), name: "diana".into(), display_name: "Diana Prince".into(), avatar_url: None, is_bot: false },
            is_online: false,
            unread_count: 5,
        },
    ]
}

pub fn mock_messages() -> Vec<Vec<Message>> {
    vec![
        // #general
        vec![
            Message { ts: "1".into(), channel_id: "C001".into(), user_id: "U001".into(), user_name: "Alice".into(), text: "Hey team, quick update on the release".into(), thread_ts: None, reply_count: 3, timestamp_display: "9:00 AM".into() },
            Message { ts: "2".into(), channel_id: "C001".into(), user_id: "U002".into(), user_name: "Bob".into(), text: "Sounds good, what's the timeline?".into(), thread_ts: None, reply_count: 0, timestamp_display: "9:02 AM".into() },
            Message { ts: "3".into(), channel_id: "C001".into(), user_id: "U001".into(), user_name: "Alice".into(), text: "We're targeting Friday. All PRs need to be merged by Thursday EOD.".into(), thread_ts: None, reply_count: 0, timestamp_display: "9:05 AM".into() },
            Message { ts: "4".into(), channel_id: "C001".into(), user_id: "U003".into(), user_name: "Charlie".into(), text: "I'll have the migration ready by Thursday".into(), thread_ts: None, reply_count: 0, timestamp_display: "9:10 AM".into() },
            Message { ts: "5".into(), channel_id: "C001".into(), user_id: "U002".into(), user_name: "Bob".into(), text: "Perfect. I'll review the PRs tomorrow morning.".into(), thread_ts: None, reply_count: 0, timestamp_display: "9:12 AM".into() },
        ],
        // #random
        vec![
            Message { ts: "1".into(), channel_id: "C002".into(), user_id: "U002".into(), user_name: "Bob".into(), text: "Anyone tried that new coffee place on 5th?".into(), thread_ts: None, reply_count: 2, timestamp_display: "10:00 AM".into() },
            Message { ts: "2".into(), channel_id: "C002".into(), user_id: "U003".into(), user_name: "Charlie".into(), text: "Yes! The cortado is amazing".into(), thread_ts: None, reply_count: 0, timestamp_display: "10:05 AM".into() },
            Message { ts: "3".into(), channel_id: "C002".into(), user_id: "U001".into(), user_name: "Alice".into(), text: "Adding it to my list for this week".into(), thread_ts: None, reply_count: 0, timestamp_display: "10:08 AM".into() },
        ],
        // #engineering
        vec![
            Message { ts: "1".into(), channel_id: "C003".into(), user_id: "U001".into(), user_name: "Alice".into(), text: "PR #142 is ready for review - refactors the auth middleware".into(), thread_ts: None, reply_count: 0, timestamp_display: "11:00 AM".into() },
            Message { ts: "2".into(), channel_id: "C003".into(), user_id: "U002".into(), user_name: "Bob".into(), text: "On it. Any breaking changes?".into(), thread_ts: None, reply_count: 0, timestamp_display: "11:15 AM".into() },
        ],
        // #design
        vec![
            Message { ts: "1".into(), channel_id: "C004".into(), user_id: "U003".into(), user_name: "Charlie".into(), text: "New mockups are in Figma. Check the #v2-redesign project".into(), thread_ts: None, reply_count: 0, timestamp_display: "2:00 PM".into() },
        ],
    ]
}

pub fn mock_dm_messages() -> Vec<Vec<Message>> {
    vec![
        // D001 - Bob
        vec![
            Message { ts: "1".into(), channel_id: "D001".into(), user_id: "U002".into(), user_name: "Bob Smith".into(), text: "Hey, can you review my PR?".into(), thread_ts: None, reply_count: 0, timestamp_display: "3:00 PM".into() },
            Message { ts: "2".into(), channel_id: "D001".into(), user_id: "U001".into(), user_name: "You".into(), text: "Sure, I'll take a look this afternoon".into(), thread_ts: None, reply_count: 0, timestamp_display: "3:05 PM".into() },
            Message { ts: "3".into(), channel_id: "D001".into(), user_id: "U002".into(), user_name: "Bob Smith".into(), text: "Thanks! It's PR #156 in the backend repo".into(), thread_ts: None, reply_count: 0, timestamp_display: "3:06 PM".into() },
        ],
        // D002 - Charlie
        vec![
            Message { ts: "1".into(), channel_id: "D002".into(), user_id: "U003".into(), user_name: "Charlie Brown".into(), text: "Hey, are you joining the design sync today?".into(), thread_ts: None, reply_count: 0, timestamp_display: "1:00 PM".into() },
        ],
        // D003 - Diana
        vec![
            Message { ts: "1".into(), channel_id: "D003".into(), user_id: "U004".into(), user_name: "Diana Prince".into(), text: "The design review is scheduled for tomorrow at 2pm".into(), thread_ts: None, reply_count: 0, timestamp_display: "Yesterday".into() },
            Message { ts: "2".into(), channel_id: "D003".into(), user_id: "U004".into(), user_name: "Diana Prince".into(), text: "Can you share the latest wireframes before then?".into(), thread_ts: None, reply_count: 0, timestamp_display: "Yesterday".into() },
        ],
    ]
}

pub fn mock_thread_replies(parent_ts: &str) -> Vec<Message> {
    vec![
        Message {
            ts: format!("{parent_ts}.1"),
            channel_id: String::new(),
            user_id: "U002".into(),
            user_name: "Bob".into(),
            text: "I can help with that! Let me check the requirements doc.".into(),
            thread_ts: Some(parent_ts.to_string()),
            reply_count: 0,
            timestamp_display: "9:15 AM".into(),
        },
        Message {
            ts: format!("{parent_ts}.2"),
            channel_id: String::new(),
            user_id: "U003".into(),
            user_name: "Charlie".into(),
            text: "Same here. I'll sync with the backend team today.".into(),
            thread_ts: Some(parent_ts.to_string()),
            reply_count: 0,
            timestamp_display: "9:20 AM".into(),
        },
        Message {
            ts: format!("{parent_ts}.3"),
            channel_id: String::new(),
            user_id: "U001".into(),
            user_name: "Alice".into(),
            text: "Great, let's regroup at standup tomorrow with updates.".into(),
            thread_ts: Some(parent_ts.to_string()),
            reply_count: 0,
            timestamp_display: "9:25 AM".into(),
        },
    ]
}
