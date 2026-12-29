//! ArtCraft website pages an app may open. They hold no sign-in and take no value from a server.

/// A page on the ArtCraft website.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum WebPage {
    /// The one-time credit packs. The browser has its own sign-in, which may be another account.
    BuyCredits,
    /// What credits are and what the plans cost.
    AboutCredits,
    /// The start page, for the plan, payments and account settings. Those open as dialogs on the
    /// website and have no address of their own.
    Account,
    /// Making a new account.
    CreateAccount,
    /// The person's own pictures.
    Library,
    /// Support.
    Help,
}

impl WebPage {
    /// The fixed address.
    pub const fn address(self) -> &'static str {
        match self {
            Self::BuyCredits => "https://app.snipebrowser.com/pricing#credits",
            Self::AboutCredits => "https://app.snipebrowser.com/pricing",
            Self::Account => "https://app.snipebrowser.com/",
            Self::CreateAccount => "https://app.snipebrowser.com/signup",
            Self::Library => "https://app.snipebrowser.com/library",
            Self::Help => "https://snipebrowser.com/support",
        }
    }
}
