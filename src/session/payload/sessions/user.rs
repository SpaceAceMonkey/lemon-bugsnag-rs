use serde::Serialize;

/// A struct which contains [User] data that can be attached to a session.
/// 
/// ```
/// use lemon_bugsnag_rs::session::payload::sessions::user::User;
/// 
/// let user = User {
///     id: Some("a_user_id".to_string())
///     , name: Some("A User".to_string())
///     , email: Some("auser@somedomain.host".to_string())
///   };
/// ```
#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
pub struct User {
    /// An value to identify the user.
    pub id: Option<String>,
    /// The user's name or username.
    pub name: Option<String>,
    /// The user's email address.
    pub email: Option<String>
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl User {
    /// Returns a [UserBuilder] for use in configuring and building [User]
    /// structs.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::sessions::user::User;
    /// 
    /// let mut ub = User::builder();
    /// ```
    pub fn builder() -> UserBuilder {
        UserBuilder {
            user: User {
                id: None,
                name: None,
                email: None
            }
        }
    }
}

/// A builder struct used to configure and build [User] structs.
/// 
/// ```
/// use lemon_bugsnag_rs::session::payload::sessions::user::User;
/// 
/// let mut ub = User::builder();
/// 
/// ub.set_id("User ID")
///     .set_name("Bob")
///     .set_email("bob@local.host");
/// 
/// let user = ub.build();
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
pub struct UserBuilder {
    user: User
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl UserBuilder {
    /// Set a value to identify the user.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::sessions::user::User;
    ///
    /// let mut ub = User::builder();
    ///
    /// ub.set_id("User ID");
    /// ```
    pub fn set_id<'a>(&mut self, id: impl Into<Option<&'a str>>) -> &mut Self {
        self.user.id = id.into().map(|item| item.into());

        self
    }

    /// Set the user's name.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::sessions::user::User;
    ///
    /// let mut ub = User::builder();
    ///
    /// ub.set_name("Alice");
    /// ```
    pub fn set_name<'a>(&mut self, name: impl Into<Option<&'a str>>) -> &mut Self {
        self.user.name = name.into().map(|item| item.into());

        self
    }

    /// Set the user's email address.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::sessions::user::User;
    ///
    /// let mut ub = User::builder();
    ///
    /// ub.set_email("alice@yourcompany.domain");
    /// ```
    pub fn set_email<'a>(&mut self, email: impl Into<Option<&'a str>>) -> &mut Self {
        self.user.email = email.into().map(|item| item.into());

        self
    }

    /// Build and return a [User] struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::sessions::user::User;
    ///
    /// let mut ub = User::builder();
    /// 
    /// ub.set_id("4")
    ///     .set_name("Ted")
    ///     .set_email("ted@your.host");
    /// 
    /// let user = ub.build();
    /// ```
    pub fn build(&self) -> User {
        self.user.clone()
    }
}