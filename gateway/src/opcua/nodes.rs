use async_trait::async_trait;

use opcua::{
    nodes::VariableBuilder,
    server::{
        address_space::{AccessLevel, AddressSpace},
        diagnostics::NamespaceMetadata,
        node_manager::{
            NodeManagerBuilder, ServerContext,
            memory::{InMemoryNodeManager, InMemoryNodeManagerBuilder, InMemoryNodeManagerImpl},
        },
    },
    types::{DataTypeId, NodeId, ObjectId, ReferenceTypeId, Variant},
};

use std::sync::{Arc, RwLock};

const NAMESPACE_URI: &str = "urn:industrial-iot:gateway:sensors";

#[derive(Clone)]
pub struct SensorValues {
    pub temperature: Arc<RwLock<f32>>,
    pub pressure: Arc<RwLock<f32>>,
    pub humidity: Arc<RwLock<f32>>,
}

impl SensorValues {
    pub fn new() -> Self {
        Self {
            temperature: Arc::new(RwLock::new(0.0)),
            pressure: Arc::new(RwLock::new(0.0)),
            humidity: Arc::new(RwLock::new(0.0)),
        }
    }
}

pub struct SensorNodeManager {
    namespace_index: u16,
}

pub type GatewayNodeManager = InMemoryNodeManager<SensorNodeManager>;

pub fn sensor_node_manager() -> impl NodeManagerBuilder {
    InMemoryNodeManagerBuilder::new(|context: ServerContext, address_space: &mut AddressSpace| {
        let namespace_index = context
            .type_tree
            .write()
            .namespaces_mut()
            .add_namespace(NAMESPACE_URI);

        address_space.add_namespace(NAMESPACE_URI, namespace_index);

        SensorNodeManager { namespace_index }
    })
}

#[async_trait]
impl InMemoryNodeManagerImpl for SensorNodeManager {
    async fn init(&self, address_space: &mut AddressSpace, _context: ServerContext) {
        let sensors = [
            ("Temperature", "Temperature"),
            ("Pressure", "Pressure"),
            ("Humidity", "Humidity"),
        ];

        let variables = sensors
            .iter()
            .map(|(name, display_name)| {
                let node_id = NodeId::new(self.namespace_index, *name);

                VariableBuilder::new(&node_id, *name, *display_name)
                    .value(Variant::Float(0.0))
                    .data_type(DataTypeId::Float)
                    .access_level(AccessLevel::CURRENT_READ)
                    .user_access_level(AccessLevel::CURRENT_READ)
                    .build()
            })
            .collect();

        address_space.add_variables(variables, &ObjectId::ObjectsFolder.into());
    }

    fn name(&self) -> &str {
        "GatewaySensorNodeManager"
    }

    fn namespaces(&self) -> Vec<NamespaceMetadata> {
        vec![NamespaceMetadata {
            namespace_uri: NAMESPACE_URI.to_string(),
            namespace_index: self.namespace_index,
            ..Default::default()
        }]
    }
}
