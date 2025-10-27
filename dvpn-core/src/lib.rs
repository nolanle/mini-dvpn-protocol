use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProtocolMessage {
    RegisterNode { id: String, region: String },
    Heartbeat { id: String, latency_ms: f64 },
    BestNodeRequest,
    BestNodeResponse { id: String, ip: String, score: f64 },
}
