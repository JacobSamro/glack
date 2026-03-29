use crate::types::*;

fn msg(ts: &str, ch: &str, uid: &str, name: &str, text: &str, time: &str) -> Message {
    Message {
        ts: ts.into(), channel_id: ch.into(), user_id: uid.into(), user_name: name.into(),
        text: text.into(), thread_ts: None, reply_count: 0, timestamp_display: time.into(),
        reactions: vec![], attachments: vec![],
    }
}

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
            is_online: true, unread_count: 2,
        },
        DirectMessage {
            channel_id: "D002".into(),
            user: User { id: "U003".into(), name: "charlie".into(), display_name: "Charlie Brown".into(), avatar_url: None, is_bot: false },
            is_online: true, unread_count: 0,
        },
        DirectMessage {
            channel_id: "D003".into(),
            user: User { id: "U004".into(), name: "diana".into(), display_name: "Diana Prince".into(), avatar_url: None, is_bot: false },
            is_online: false, unread_count: 5,
        },
    ]
}

pub fn mock_messages() -> Vec<Vec<Message>> {
    vec![
        // #general
        vec![
            {
                let mut m = msg("1", "C001", "U001", "Alice", "Hey team, quick update on the release", "9:00 AM");
                m.reply_count = 3;
                m.reactions = vec![
                    Reaction { emoji: "👍".into(), count: 3, reacted_by_me: true },
                    Reaction { emoji: "🎉".into(), count: 1, reacted_by_me: false },
                ];
                m
            },
            msg("2", "C001", "U002", "Bob", "Sounds good, what's the timeline?", "9:02 AM"),
            msg("3", "C001", "U001", "Alice", "We're targeting Friday. All PRs need to be merged by Thursday EOD.", "9:05 AM"),
            msg("4", "C001", "U003", "Charlie", "I'll have the migration ready by Thursday", "9:10 AM"),
            {
                let mut m = msg("5", "C001", "U002", "Bob", "Perfect. I'll review the PRs tomorrow morning.", "9:12 AM");
                m.reactions = vec![Reaction { emoji: "👍".into(), count: 1, reacted_by_me: false }];
                m
            },
        ],
        // #random
        vec![
            {
                let mut m = msg("1", "C002", "U002", "Bob", "Anyone tried that new coffee place on 5th?", "10:00 AM");
                m.reply_count = 2;
                m.reactions = vec![
                    Reaction { emoji: "❤️".into(), count: 2, reacted_by_me: false },
                    Reaction { emoji: "😀".into(), count: 1, reacted_by_me: true },
                ];
                m
            },
            msg("2", "C002", "U003", "Charlie", "Yes! The cortado is amazing", "10:05 AM"),
            msg("3", "C002", "U001", "Alice", "Adding it to my list for this week", "10:08 AM"),
            {
                let mut m = msg("4", "C002", "U003", "Charlie", "Check out this sunset from the office rooftop!", "10:30 AM");
                m.attachments = vec![Attachment {
                    file_name: "sunset.png".into(),
                    file_type: AttachmentType::Image,
                    url: "assets/sunset.png".into(),
                    file_size: "2.4 MB".into(),
                }];
                m
            },
        ],
        // #engineering
        vec![
            msg("1", "C003", "U001", "Alice", "PR #142 is ready for review - refactors the auth middleware", "11:00 AM"),
            msg("2", "C003", "U002", "Bob", "On it. Any breaking changes?", "11:15 AM"),
            {
                let mut m = msg("3", "C003", "U001", "Alice", "Here's the updated API spec for the new endpoints", "11:30 AM");
                m.attachments = vec![Attachment {
                    file_name: "api-spec-v2.pdf".into(),
                    file_type: AttachmentType::File,
                    url: "assets/api-spec.pdf".into(),
                    file_size: "1.2 MB".into(),
                }];
                m
            },
            {
                let mut m = msg("4", "C003", "U002", "Bob", "Recorded the demo walkthrough", "2:00 PM");
                m.attachments = vec![Attachment {
                    file_name: "demo-walkthrough.mp4".into(),
                    file_type: AttachmentType::Video,
                    url: "assets/demo.mp4".into(),
                    file_size: "45 MB".into(),
                }];
                m
            },
        ],
        // #design
        vec![
            msg("1", "C004", "U003", "Charlie", "New mockups are in Figma. Check the #v2-redesign project", "2:00 PM"),
        ],
    ]
}

pub fn mock_dm_messages() -> Vec<Vec<Message>> {
    vec![
        vec![
            msg("1", "D001", "U002", "Bob Smith", "Hey, can you review my PR?", "3:00 PM"),
            msg("2", "D001", "U001", "You", "Sure, I'll take a look this afternoon", "3:05 PM"),
            msg("3", "D001", "U002", "Bob Smith", "Thanks! It's PR #156 in the backend repo", "3:06 PM"),
        ],
        vec![
            msg("1", "D002", "U003", "Charlie Brown", "Hey, are you joining the design sync today?", "1:00 PM"),
        ],
        vec![
            msg("1", "D003", "U004", "Diana Prince", "The design review is scheduled for tomorrow at 2pm", "Yesterday"),
            msg("2", "D003", "U004", "Diana Prince", "Can you share the latest wireframes before then?", "Yesterday"),
        ],
    ]
}

pub fn mock_thread_replies(parent_ts: &str) -> Vec<Message> {
    vec![
        {
            let mut m = msg(&format!("{parent_ts}.1"), "", "U002", "Bob", "I can help with that! Let me check the requirements doc.", "9:15 AM");
            m.thread_ts = Some(parent_ts.to_string());
            m
        },
        {
            let mut m = msg(&format!("{parent_ts}.2"), "", "U003", "Charlie", "Same here. I'll sync with the backend team today.", "9:20 AM");
            m.thread_ts = Some(parent_ts.to_string());
            m
        },
        {
            let mut m = msg(&format!("{parent_ts}.3"), "", "U001", "Alice", "Great, let's regroup at standup tomorrow with updates.", "9:25 AM");
            m.thread_ts = Some(parent_ts.to_string());
            m.reactions = vec![Reaction { emoji: "👍".into(), count: 2, reacted_by_me: false }];
            m
        },
    ]
}
