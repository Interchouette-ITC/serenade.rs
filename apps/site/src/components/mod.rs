use rangular::host::{Host, HostError, Value};

pub mod architecture;
#[path = "components.rs"]
pub mod components_page;
pub mod consent_banner;
pub mod getting_started;
pub mod home;
pub mod site_footer;
pub mod site_header;
pub mod site_layout;

pub(crate) struct StaticHost;

impl Host for StaticHost {
    fn get(&self, name: &str) -> Option<Value> {
        let value = match name {
            "space" => " ",
            "architectureTree" => {
                "Your application\n├── Kernel        the conductor\n├── Bundles       your arrangements\n├── Components    instruments, ready to play\n└── Adapters      your choice of venue"
            }
            "setupCommands" => {
                "rustup target add wasm32-unknown-unknown\ncargo install serenade-cli --locked\ncargo new my-app && cd my-app\ncargo add serenade-framework --rename serenade"
            }
            "coreCommands" => {
                "git clone https://github.com/Interchouette-ITC/Serenade.git\ncd Serenade\nmake test\nmake demo"
            }
            "spaCommands" => {
                "make spa\npython3 -m http.server 4173 --bind 127.0.0.1 --directory examples/demo-monorepo/apps/demo-spa/dist"
            }
            "ssgCommands" => {
                "make ssg\npython3 -m http.server 4173 --bind 127.0.0.1 --directory examples/demo-monorepo/apps/demo-ssg/dist"
            }
            "mcpConfig" => {
                "{\n  \"servers\": {\n    \"serenade-rangular\": {\n      \"type\": \"stdio\",\n      \"command\": \"serenade-rangular-mcp\",\n      \"args\": [\"--profile\", \"all\"]\n    }\n  }\n}"
            }
            _ => return None,
        };
        Some(Value::Str(value.to_owned()))
    }

    fn call(&mut self, name: &str, _: &[Value]) -> Result<Value, HostError> {
        Err(HostError::UnknownMember(name.to_owned()))
    }
}
