use serde::{Deserialize, Serialize};

pub type TabId = u64;

/// Messages accepted from the trusted, local chrome document. Network pages
/// never receive this content manager, so they cannot call these actions.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum ChromeAction {
    NewTab {
        #[serde(default)]
        private: bool,
    },
    SelectTab {
        id: TabId,
    },
    CloseTab {
        id: TabId,
    },
    Navigate {
        value: String,
    },
    Back,
    Forward,
    Reload,
}

pub fn parse_action(message: &str) -> Result<ChromeAction, serde_json::Error> {
    serde_json::from_str(message)
}

/// This is the complete data contract sent to the HTML/CSS chrome. It contains
/// only display state; navigation and WebKit objects remain native-side.
#[derive(Debug, Serialize)]
pub struct ChromeState {
    pub tabs: Vec<ChromeTab>,
    pub active: Option<TabId>,
    pub url: String,
    pub status: String,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub loading: bool,
}

#[derive(Debug, Serialize)]
pub struct ChromeTab {
    pub id: TabId,
    pub title: String,
    pub private: bool,
}

#[cfg(test)]
mod tests {
    use super::{parse_action, ChromeAction};

    #[test]
    fn accepts_the_small_explicit_chrome_protocol() {
        assert_eq!(
            parse_action(r#"{"type":"new-tab","private":true}"#).unwrap(),
            ChromeAction::NewTab { private: true }
        );
        assert_eq!(
            parse_action(r#"{"type":"select-tab","id":42}"#).unwrap(),
            ChromeAction::SelectTab { id: 42 }
        );
        assert_eq!(
            parse_action(r#"{"type":"navigate","value":"example.com"}"#).unwrap(),
            ChromeAction::Navigate {
                value: "example.com".to_owned()
            }
        );
    }

    #[test]
    fn rejects_unknown_actions() {
        assert!(parse_action(r#"{"type":"execute-shell","value":"no"}"#).is_err());
    }
}
