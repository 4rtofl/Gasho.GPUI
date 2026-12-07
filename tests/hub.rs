use gasho_gpui::hub::{Health, PROTOCOLS, WellKnown};

#[test]
fn reads_health() {
    let health: Health = serde_json::from_str(r#"{"ok":true,"version":"1.3.1","protocol":1}"#).unwrap();
    assert_eq!(
        health,
        Health {
            ok: true,
            version: "1.3.1".into(),
            protocol: 1
        }
    );
    assert!(PROTOCOLS.contains(&health.protocol));
}

// gasho-hub answers its own /api/health with "self": true when it checks itself.
#[test]
fn reads_health_with_more_fields() {
    let health: Health = serde_json::from_str(r#"{"ok":true,"version":"1.3.1","protocol":1,"self":true}"#).unwrap();
    assert_eq!(health.protocol, 1);
}

#[test]
fn reads_well_known() {
    let known: WellKnown = serde_json::from_str(r#"{"hub":"http://host:7742"}"#).unwrap();
    assert_eq!(known.hub, "http://host:7742");
}
