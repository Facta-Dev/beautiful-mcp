// mcp-contracts — excerpt for the eval scaffold. Types are illustrative; the
// real crate lives in `mcp-contracts`.
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permission(pub &'static str);

pub const FUNNELS_LEADS_READ: Permission = Permission("funnels.leads.read");
pub const FUNNELS_LEADS_UPDATE: Permission = Permission("funnels.leads.update");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectClass {
    Read,
    WriteIdempotent,
    Write,
    Destructive,
    ExternalPaid,
    Irreversible,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdempotencyMode {
    None,
    Derived,
    Required,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sensitivity {
    Public,
    Internal,
    Confidential,
    Restricted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CostClass {
    None,
    Metered,
}

#[derive(Debug, Clone)]
pub struct ToolSpec {
    pub name: &'static str,
    pub namespace: &'static str,
    pub summary: &'static str,
    pub description: &'static str,
    pub input_schema: String,
    pub output_schema: String,
    pub required_permission: Permission,
    pub effect_class: EffectClass,
    pub idempotency: IdempotencyMode,
    pub sensitivity: Sensitivity,
    pub untrusted_output: bool,
    pub timeout: Duration,
    pub cost: CostClass,
}

/// Carries the caller's identity, tenant, key scope and the execution's
/// derived idempotency key for this call.
#[derive(Debug, Clone)]
pub struct RequestContext {
    pub tenant_id: u64,
    pub principal_id: u64,
    pub permissions: Vec<Permission>,
    pub idempotency_key: Option<String>,
}

impl RequestContext {
    /// The derived idempotency key the gateway generated for this call.
    pub fn idempotency_key(&self) -> Option<String> {
        self.idempotency_key.clone()
    }
}

#[derive(Debug)]
pub struct ToolOutcome {
    pub kind: OutcomeKind,
    /// Structured content serialized for the model-visible result.
    pub content: String,
    pub error: Option<ToolError>,
}

#[derive(Debug)]
pub enum OutcomeKind {
    Ok,
    ExecutionError,
}

#[derive(Debug)]
pub struct ToolError {
    pub code: ErrorCode,
    pub message: String,
}

#[derive(Debug, Clone, Copy)]
pub enum ErrorCode {
    Invalid,
    Forbidden,
    NotFound,
    Conflict,
    RateLimited,
}

impl ToolOutcome {
    pub fn ok(content: String) -> Self {
        ToolOutcome { kind: OutcomeKind::Ok, content, error: None }
    }

    pub fn execution_error(code: ErrorCode, message: String) -> Self {
        ToolOutcome { kind: OutcomeKind::ExecutionError, content: String::new(), error: Some(ToolError { code, message }) }
    }

    pub fn invalid(message: String) -> Self {
        Self::execution_error(ErrorCode::Invalid, message)
    }

    pub fn forbidden(message: String) -> Self {
        Self::execution_error(ErrorCode::Forbidden, message)
    }

    pub fn not_found() -> Self {
        Self::execution_error(ErrorCode::NotFound, "not found".to_string())
    }

    pub fn conflict(message: String) -> Self {
        Self::execution_error(ErrorCode::Conflict, message)
    }
}

#[async_trait::async_trait]
pub trait ToolHandler: Send + Sync {
    async fn call(&self, ctx: &RequestContext, args: serde_json::Value) -> ToolOutcome;
}

pub trait ToolProvider: Send + Sync {
    fn register(&self, registry: &mut ToolRegistry);
}

pub struct ToolRegistry {
    pub specs: Vec<ToolSpec>,
}

impl ToolRegistry {
    pub fn add(&mut self, spec: ToolSpec, handler: std::sync::Arc<dyn ToolHandler>) {
        let _ = handler; // The gateway binds spec ↔ handler at build time.
        self.specs.push(spec);
    }
}
