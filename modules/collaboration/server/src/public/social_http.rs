//! Social owner HTTP ingress. No session, Company or member authority here.
pub const CONTRACT_VERSION: &str = "collaboration.social.http.v1";

pub use crate::adapters::social_http::{
    CommentsQuery, FeedQuery, SocialAudienceOptionsData, SocialCommentsData, SocialFeedData,
    SocialHttpBackend, SocialHttpCommandRequest, SocialHttpCommentsRequest, SocialHttpFuture,
    SocialHttpPageRequest, SocialHttpReadReply, SocialHttpReadRequest, SocialHttpRevisionsRequest, SocialHttpSourceEntryRequest, SocialSourceEntryData,
    SocialHttpState, SocialHttpStoriesRequest, SocialHttpTarget, SocialPageData, SocialPageQuery, SocialPresentationData,
    SocialReadKind, SocialThreadData, ThreadQuery, cancel_comment_upload, cancel_edit_upload,
    comment_action, create_comment, create_comment_upload, create_edit_upload, create_post,
    create_story, read_feed, read_page, read_post_comments, read_post_revisions, read_stories, read_thread,
    set_post_follow,
    set_reaction, set_topic_follow, social_router,
};
pub use crate::adapters::social_http_wire::{DecodedSocialCommand, decode_social_command};
