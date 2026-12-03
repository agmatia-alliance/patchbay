wit_bindgen::generate!({
    path: "../../../wit/patchbay.wit",
    world: "provider",
});

use agmatia::patchbay::host_capabilities;
use agmatia::patchbay::types::FieldKind;

struct SshPlugin;

impl Guest for SshPlugin {
    fn provider_name() -> String {
        "SSH".into()
    }

    fn auth_schema() -> Vec<AuthField> {
        vec![
            AuthField {
                key: "host".into(),
                label: "Host / IP".into(),
                kind: FieldKind::Text,
                required: true,
            },
            AuthField {
                key: "key_path".into(),
                label: "Private Key".into(),
                kind: FieldKind::FilePath,
                required: false,
            },
        ]
    }

    fn list_nodes() -> Result<Vec<Node>, String> {
        host_capabilities::log("Завантаження вузлів із SSH-провайдера...");
        Ok(vec![Node {
            id: "srv-1".into(),
            label: "prod-gateway".into(),
            subtitle: "10.0.0.12:22".into(),
            online: true,
        }])
    }

    fn context_actions(_node: Node) -> Vec<RibbonAction> {
        vec![
            RibbonAction {
                id: "ssh.shell".into(),
                title: "Open Shell".into(),
                shortcut: Some("Cmd+T".into()),
            },
            RibbonAction {
                id: "ssh.sftp".into(),
                title: "Browse SFTP".into(),
                shortcut: None,
            },
        ]
    }

    fn execute_action(node_id: String, action_id: String) -> Result<WorkspaceSurface, String> {
        match action_id.as_str() {
            "ssh.shell" => Ok(WorkspaceSurface::Terminal(format!("ssh://{node_id}"))),
            "ssh.sftp" => Ok(WorkspaceSurface::Inspector(vec![
                ("Protocol".into(), "SFTP v3".into()),
                ("Target Node".into(), node_id),
                ("Working Dir".into(), "/root".into()),
                ("Entries".into(), "docker-compose.yml, .ssh/, logs/".into()),
            ])),
            _ => Err(format!("Unknown action: {action_id}")),
        }
    }
}

export!(SshPlugin);
