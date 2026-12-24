//! Request and response bodies. These types are the API contract: the OpenAPI document and the
//! frontend's TypeScript types are generated from them.
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Serialize, ToSchema)]
pub struct Data<T: ToSchema> {
    pub data: T,
}

#[derive(Serialize, ToSchema)]
pub struct Page<T: ToSchema> {
    pub data: Vec<T>,
    pub meta: PageMeta,
}

#[derive(Serialize, ToSchema)]
pub struct PageMeta {
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
}

/// Declares a response model.
macro_rules! model {
    ($($(#[$meta:meta])* $name:ident { $($(#[$fm:meta])* $field:ident : $ty:ty),* $(,)? })*) => {
        $($(#[$meta])* #[derive(Clone, Serialize, Deserialize, ToSchema)]
        pub struct $name { $($(#[$fm])* pub $field: $ty),* })*
    };
}

model! {
    Department { id: Uuid, name: String, abbr: String, slug: String, color: String, icon: String }
    DepartmentCount { #[serde(flatten)] department: Department, projects: i64 }
    Category { name: String, slug: String }
    CategoryOption { id: Uuid, name: String, slug: String }
    Tag { name: String, slug: String }
    Meta { departments: Vec<DepartmentCount>, categories: Vec<CategoryOption> }
    Person {
        id: Uuid, handle: String, name: String,
        /// Changes whenever the picture does; null when there is none.
        avatar: Option<String>,
        affiliation: String, verified: bool,
        /// Carries the badge of the first 20 builders instead of the usual check mark.
        pioneer: bool,
        /// The one person who runs UBuild.
        ceo: bool, department: Department,
    }
    /// `theme` is none, christmas, new_year, valentines, graduation, fiesta or halloween. `maintenance` closes the site to visitors.
    Site { theme: String, maintenance: bool }
    Cover { id: Uuid, width: i32, height: i32, alt: Option<String> }
    ProjectCard {
        id: Uuid, slug: String, title: String, short_description: String, cover: Option<Cover>,
        /// Address of the logo below /v1/media/logos; a new picture gets a new one.
        logo: Option<Uuid>,
        department: Department, category: Category,
        dev_status: String, project_type: String, creator: Person, team_size: i64,
        /// Everyone on the project, its owner first.
        #[serde(default)] #[schema(required = true)] team: Vec<Contributor>,
        votes: i64, review_count: i64, rating: Option<f64>, published_at: DateTime<Utc>,
    }
    RankedProject { rank: i32, period_votes: i32, project: ProjectCard }
    /// Someone found by name. Only verified people with a public profile are listed.
    FoundPerson { #[serde(flatten)] person: Person, bio: String, joined_at: DateTime<Utc>, badges: Vec<String>, projects: i64, votes: i64 }
    PostCard {
        id: Uuid, slug: String, title: String, excerpt: String, cover: Option<Uuid>, author: Option<Person>,
        /// Reading time.
        minutes: i32,
        /// Null while the post is a draft.
        published_at: Option<DateTime<Utc>>, updated_at: DateTime<Utc>,
    }
    Post {
        #[serde(flatten)] card: PostCard,
        /// Sanitised HTML rendered from the author's Markdown.
        body_html: String,
    }
    PostEditor { #[serde(flatten)] card: PostCard, body_md: String }
    Stats { projects: i64, creators: i64, departments: i64, votes: i64 }
    Home { stats: Stats, featured: Option<ProjectCard>, weekly: Vec<RankedProject>, recent: Vec<ProjectCard>, departments: Vec<DepartmentCount> }
    /// The one project on the billboard this week.
    Spotlight {
        project: Option<ProjectCard>,
        /// Null for the pick from before the first vote.
        since: Option<DateTime<Utc>>, votes: i32, senators: Vec<Person>,
        /// When the next winner goes up.
        next_at: DateTime<Utc>,
    }
    /// The open vote of this week. Nobody sees the count per project before it closes.
    Senate { seated: bool, closes_at: DateTime<Utc>, senators: Vec<Person>, voted: i64, choice: Option<ProjectCard> }
    Image { id: Uuid, width: i32, height: i32, caption: Option<String>, alt_text: Option<String>, is_cover: bool }
    Member { id: Uuid, person: Person, role_title: String, status: String, can_edit: bool }
    Contributor { person: Person, role_title: String }
    Links {
        website_url: Option<String>, github_url: Option<String>, docs_url: Option<String>, download_url: Option<String>, other_url: Option<String>,
        youtube_id: Option<String>,
    }
    ProjectDetail {
        #[serde(flatten)] card: ProjectCard,
        /// Sanitised HTML rendered from the author's Markdown.
        description_html: String,
        links: Links, additional_departments: Vec<Department>, tags: Vec<Tag>, images: Vec<Image>, academic_year: Option<String>,
        started_on: Option<NaiveDate>, completed_on: Option<NaiveDate>, updated_at: DateTime<Utc>, week_votes: i32,
        /// Number of reviews with one to five stars, in that order.
        rating_distribution: Vec<i64>,
        related: Vec<ProjectCard>,
    }
    Leaderboard { period: String, starts_at: Option<DateTime<Utc>>, ends_at: Option<DateTime<Utc>>, entries: Vec<RankedProject>, total: i64 }
    ArchivedWeek { week_start: NaiveDate, starts_at: DateTime<Utc>, ends_at: DateTime<Utc>, projects: i64, winner: Option<ArchivedResult> }
    ArchivedResult {
        rank: i32, title: String,
        /// Null once the project is no longer public.
        slug: Option<String>,
        creator_name: String, department: Option<Department>, category: Option<Category>, votes: i32, total_votes: i32,
    }
    WeekResults { week_start: NaiveDate, starts_at: DateTime<Utc>, ends_at: DateTime<Utc>, results: Vec<ArchivedResult> }
    Review { id: Uuid, reviewer: Person, rating: i32, body: String, created_at: DateTime<Utc>, edited: bool, mine: bool }
    Achievement { week_start: NaiveDate, rank: i32, title: String, slug: Option<String>, votes: i32 }
    Profile {
        #[serde(flatten)] person: Person,
        /// False when the person keeps their profile private; the remaining fields are then empty.
        is_public: bool,
        bio: String, github_url: Option<String>, linkedin_url: Option<String>, facebook_url: Option<String>, instagram_url: Option<String>, tiktok_url: Option<String>, youtube_url: Option<String>, x_url: Option<String>, portfolio_url: Option<String>, joined_at: DateTime<Utc>,
        /// founder, weekly_winner, top_contributor, top_fan, creator, early_member; the most important first.
        badges: Vec<String>,
        owned: Vec<ProjectCard>, collaborations: Vec<ProjectCard>, achievements: Vec<Achievement>,
    }

    /// What the virtual ID shows besides the person. The code is for the QR link only.
    MemberCard {
        /// Our own number, for the few accounts without a student ID.
        number: i32, student_id: Option<String>, code: String, joined_at: DateTime<Utc>,
        /// Whether the university affiliation is confirmed.
        confirmed: bool,
        /// The printed card: requested, ready to collect, or null when there is no open request.
        request: Option<String>,
    }
    /// `state` is requested, ready, handed_over or cancelled.
    CardRequest { id: Uuid, person: Person, card: MemberCard, state: String, created_at: DateTime<Utc> }

    /// A device this person is signed in on.
    Session {
        id: Uuid,
        user_agent: Option<String>,
        created_at: DateTime<Utc>,
        last_used_at: DateTime<Utc>,
        current: bool,
    }
    Me { person: Person, role: String, owner: bool,
        /// Holds one of the ten seats that choose the Spotlight.
        senator: bool,
        verification_status: String, verification_note: Option<String>, suspended: bool, two_step: bool, unread: i64, invitations: i64, deletion_requested: bool,
        /// The badge of the first 20 builders: offered, ready once they are on a published project, accepted, or null without an invitation.
        badge: Option<String> }
    MyProfile { handle: String, bio: String, github_url: Option<String>, linkedin_url: Option<String>, facebook_url: Option<String>, instagram_url: Option<String>, tiktok_url: Option<String>, youtube_url: Option<String>, x_url: Option<String>, portfolio_url: Option<String>, is_public: bool, show_achievements: bool }
    Identity {
        first_name: String, middle_name: Option<String>, surname: String, birthdate: NaiveDate, phone: String, student_id: Option<String>,
        affiliation: String, department_id: Uuid,
    }
    ProjectStats { views: i64, votes: i64, week_votes: i64, reviews: i64, rating: Option<f64> }
    MyProject {
        id: Uuid, slug: String, title: String,
        /// draft, pending_review, published, rejected or archived.
        state: String,
        /// State of the version in progress, if any: draft, pending or rejected.
        working_state: Option<String>,
        rejection_reason: Option<String>, is_owner: bool, can_edit: bool, role_title: String, published_at: Option<DateTime<Utc>>, updated_at: DateTime<Utc>, stats: ProjectStats,
    }
    Invitation { id: Uuid, project_id: Uuid, title: String, role_title: String, can_edit: bool, invited_by: Option<Person>, created_at: DateTime<Utc> }
    ProjectIcon { logo: Option<Uuid>, cover: Option<Cover>, department: Department }
    Notification {
        id: Uuid, kind: String, title: Option<String>, slug: Option<String>, project_id: Option<Uuid>, actor: Option<Person>,
        /// The public version's pictures, or the newest version's before that. Null once the reader may not see the project.
        icon: Option<ProjectIcon>,
        rank: Option<i32>, approved: Option<bool>, note: Option<String>, read: bool, created_at: DateTime<Utc>,
    }
    ViewerProjectState { id: Uuid, voted: bool, bookmarked: bool, member: bool, votes: i32, week_votes: i32 }
    MyReview { rating: i32, body: String }
    VoteResult { voted: bool, votes: i32, week_votes: i32 }

    DraftVersion {
        id: Uuid, version_no: i32, state: String, title: String, short_description: String, description_md: String, primary_department_id: Uuid, category_id: Option<Uuid>,
        dev_status: Option<String>, project_type: String, started_on: Option<NaiveDate>, completed_on: Option<NaiveDate>, academic_year: Option<String>, website_url: Option<String>,
        github_url: Option<String>, docs_url: Option<String>, download_url: Option<String>, other_url: Option<String>, youtube_id: Option<String>, rejection_reason: Option<String>,
        logo: Option<Uuid>, images: Vec<Image>, tags: Vec<Tag>,
    }
    ProjectEditor { id: Uuid, slug: String, state: String, published: bool, is_owner: bool, can_edit: bool, owner: Person, version: DraftVersion, members: Vec<Member> }
    Preview { editor: ProjectEditor, description_html: String }

    AdminOverview { pending_users: i64, pending_projects: i64, open_reports: i64, deletion_requests: i64, users: i64, published_projects: i64, suspended_users: i64, card_requests: i64 }
    AdminUser { person: Person, verification_status: String, role: String, suspended: bool, deletion_requested: bool, created_at: DateTime<Utc> }
    AdminIdentity {
        person: Person, first_name: String, middle_name: Option<String>, surname: String, birthdate: NaiveDate, phone: String, student_id: Option<String>, email: Option<String>,
        email_confirmed: bool, verification_status: String, verification_note: Option<String>, suspended: bool, suspension_reason: Option<String>, role: String, founder: bool, created_at: DateTime<Utc>,
    }
    QueueItem { project_id: Uuid, title: String, short_description: String, version_no: i32, is_update: bool, owner: Person, submitted_at: DateTime<Utc> }
    AdminProject { id: Uuid, slug: String, title: String, state: String, owner: Person, votes: i32, updated_at: DateTime<Utc> }
    Report {
        id: Uuid, target_type: String, target_id: Uuid, project_title: Option<String>, project_slug: Option<String>, excerpt: Option<String>, author: Option<Person>,
        reason: String, details: Option<String>, reporter: Option<Person>, status: String, created_at: DateTime<Utc>,
    }
    ContentItem { id: Uuid, kind: String, body: String, rating: Option<i32>, author: Option<Person>, project_title: String, project_slug: String, created_at: DateTime<Utc> }
    AuditEntry {
        id: i64, actor: Option<Person>, action: String, target_type: String, target_id: Option<String>,
        #[schema(value_type = Object)] meta: serde_json::Value,
        created_at: DateTime<Utc>,
    }
    TaxonomyItem { id: Uuid, name: String, slug: String, abbr: Option<String>, color: Option<String>, icon: Option<String>, is_active: bool, sort_order: i32, uses: i64 }
}

#[derive(Serialize, ToSchema)]
pub struct Created {
    pub id: Uuid,
}

/// Declares a JSON request body.
macro_rules! input {
    ($($name:ident { $($(#[$fm:meta])* $field:ident : $ty:ty),* $(,)? })*) => {
        $(#[derive(Deserialize, ToSchema)] #[serde(deny_unknown_fields)]
        pub struct $name { $($(#[$fm])* pub $field: $ty),* })*
    };
}

input! {
    Register {
        first_name: String, middle_name: Option<String>, surname: String, birthdate: NaiveDate, phone: String, student_id: String, affiliation: String, department_id: Uuid,
        email: String, password: String,
        /// The person agreed to the privacy notice.
        consent: bool,
    }
    IdentityInput { first_name: String, middle_name: Option<String>, surname: String, birthdate: NaiveDate, phone: String, student_id: String, affiliation: String, department_id: Uuid }
    ProfileInput { handle: Option<String>, bio: String, github_url: Option<String>, linkedin_url: Option<String>, facebook_url: Option<String>, instagram_url: Option<String>, tiktok_url: Option<String>, youtube_url: Option<String>, x_url: Option<String>, portfolio_url: Option<String>, is_public: bool, show_achievements: bool }
    NewProject { title: String }
    DraftInput {
        title: String, short_description: String, description_md: String, primary_department_id: Uuid, category_id: Option<Uuid>, dev_status: Option<String>, project_type: String,
        started_on: Option<NaiveDate>, completed_on: Option<NaiveDate>, academic_year: Option<String>, website_url: Option<String>, github_url: Option<String>, docs_url: Option<String>,
        download_url: Option<String>, other_url: Option<String>, youtube_url: Option<String>, tags: Vec<String>,
    }
    ImageMeta { id: Uuid, caption: Option<String>, alt_text: Option<String>, is_cover: bool }
    Archive { archived: bool }
    Invite { handle: String, role_title: String, can_edit: bool }
    MemberInput { role_title: String, can_edit: bool }
    InvitationReply { accept: bool }
    ReviewInput { rating: i16, body: String }
    ReportInput { target_type: String, target_id: Uuid, reason: String, details: Option<String> }
    MarkRead {
        /// Omit to mark everything as read.
        id: Option<Uuid>,
    }
    TwoStepInput { on: bool }
    DeletionInput { reason: Option<String> }
    Verdict { approve: bool, note: Option<String>, #[serde(default)] release_student_id: bool }
    RoleInput { role: String }
    FounderInput { founder: bool }
    SuspensionInput { suspended: bool, reason: Option<String> }
    SenatorInput { seated: bool }
    SpotlightVote { project_id: Uuid }
    NewPost { title: String }
    PostInput { title: String, excerpt: String, body_md: String, published: bool }
    RemovalInput { reason: Option<String> }
    CardDecision { state: String }
    ThemeInput { theme: String }
    MaintenanceInput { on: bool }
    ReportDecision { status: String, note: Option<String> }
    TaxonomyInput { name: String, abbr: Option<String>, color: Option<String>, icon: Option<String>, is_active: bool, sort_order: Option<i32> }
}

#[derive(Deserialize, IntoParams)]
pub struct DiscoverQuery {
    pub q: Option<String>,
    pub department: Option<String>,
    pub category: Option<String>,
    pub status: Option<String>,
    #[serde(rename = "type")]
    pub project_type: Option<String>,
    /// Comma-separated tag slugs; a project must have all of them.
    pub tags: Option<String>,
    /// trending, votes, rating, recent (default), oldest or relevance.
    pub sort: Option<String>,
    pub page: Option<i64>,
}

#[derive(Deserialize, IntoParams)]
pub struct LeaderboardQuery {
    /// week (default), month, all, or rated: the best stars of all time.
    pub period: Option<String>,
    pub department: Option<String>,
    pub category: Option<String>,
    pub status: Option<String>,
    pub page: Option<i64>,
}

#[derive(Deserialize, IntoParams)]
pub struct ListQuery {
    pub q: Option<String>,
    pub sort: Option<String>,
    pub status: Option<String>,
    pub kind: Option<String>,
    pub page: Option<i64>,
}

#[derive(Deserialize, IntoParams)]
pub struct IdsQuery {
    /// Comma-separated project ids, at most 60.
    pub ids: String,
}
