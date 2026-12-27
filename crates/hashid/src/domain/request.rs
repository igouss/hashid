//! What the caller wants an ID *for*.

use chrono::{DateTime, Utc};

use crate::error::{IdError, Result};

/// The content an ID is derived from.
///
/// IDs are content-addressed: the same `title`, `description`, `creator`,
/// `created_at` and nonce always produce the same ID. In practice `created_at`
/// supplies the entropy that keeps two identically-titled records apart, which
/// is why it defaults to *now* and why two records created in the same
/// nanosecond with the same content are the case the escalation ladder exists
/// for.
///
/// ```
/// # use hashid::Request;
/// let request: Request = Request::from_nanos("Fix the flaky test", 1_783_686_896_789_012_345)
///     .with_description("It fails on CI about one run in five.")
///     .with_creator("iouri")
///     .with_population(1_200);
///
/// assert_eq!(request.created_at_nanos(), 1_783_686_896_789_012_345);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    /// The primary content field. Always hashed.
    pub title: &'a str,
    /// Optional body. Hashed as an empty string when absent.
    pub description: Option<&'a str>,
    /// Optional author. Hashed as an empty string when absent.
    pub creator: Option<&'a str>,
    /// The instant the record was created, as nanoseconds since the Unix
    /// epoch. The de facto entropy source.
    ///
    /// Private, and validated by every constructor, because this number is
    /// hashed verbatim. A `DateTime<Utc>` can hold instants that have no
    /// nanosecond representation — before 1677 or after 2262 — and silently
    /// hashing those as zero would mint one colliding ID for all of them.
    created_at_nanos: i64,
    /// Roughly how many IDs already exist. Picks the starting hash length.
    pub population: usize,
}

impl<'a> Request<'a> {
    /// A request for `title` created at `created_at_nanos`, against an
    /// unknown population. Never reads the clock.
    ///
    /// Total, because every `i64` is a representable instant.
    #[must_use]
    pub fn from_nanos(title: &'a str, created_at_nanos: i64) -> Self {
        Self {
            title,
            description: None,
            creator: None,
            created_at_nanos,
            population: 0,
        }
    }

    /// A request for `title` created at `created_at`, against an unknown
    /// population. Never reads the clock.
    ///
    /// # Errors
    ///
    /// [`IdError::TimestampOutOfRange`] when `created_at` has no nanosecond
    /// representation — before 1677-09-21 or after 2262-04-11.
    pub fn from_datetime(title: &'a str, created_at: DateTime<Utc>) -> Result<Self> {
        let nanos = created_at
            .timestamp_nanos_opt()
            .ok_or_else(|| IdError::TimestampOutOfRange {
                timestamp: created_at.to_rfc3339(),
            })?;
        Ok(Self::from_nanos(title, nanos))
    }

    /// Pin the creation instant on an existing request.
    ///
    /// # Errors
    ///
    /// [`IdError::TimestampOutOfRange`] when `created_at` has no nanosecond
    /// representation — before 1677-09-21 or after 2262-04-11.
    pub fn at(mut self, created_at: DateTime<Utc>) -> Result<Self> {
        self.created_at_nanos =
            created_at
                .timestamp_nanos_opt()
                .ok_or_else(|| IdError::TimestampOutOfRange {
                    timestamp: created_at.to_rfc3339(),
                })?;
        Ok(self)
    }

    /// Pin the creation instant as nanoseconds since the Unix epoch.
    ///
    /// Total, because every `i64` is a representable instant. This is what a
    /// boundary hands over: the number crosses verbatim, with no date type to
    /// convert and nothing to reject.
    #[must_use]
    pub fn at_nanos(mut self, created_at_nanos: i64) -> Self {
        self.created_at_nanos = created_at_nanos;
        self
    }

    /// The creation instant, as the nanoseconds that get hashed.
    #[must_use]
    pub fn created_at_nanos(&self) -> i64 {
        self.created_at_nanos
    }

    /// Roughly how many IDs already exist, so the hash starts wide enough.
    #[must_use]
    pub fn with_population(mut self, population: usize) -> Self {
        self.population = population;
        self
    }

    /// Attach a description to hash.
    #[must_use]
    pub fn with_description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    /// Attach a creator to hash.
    #[must_use]
    pub fn with_creator(mut self, creator: &'a str) -> Self {
        self.creator = Some(creator);
        self
    }
}
