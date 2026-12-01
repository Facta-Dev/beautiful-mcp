// slices/funnels/adapters-mcp — the existing provider the new tool must
// follow. `tools_list` returns the leads of one stage for the caller's tenant.
use crate::contracts::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListLeadsArgs {
    pub stage: Stage,
    #[serde(default)]
    pub limit: u16,
}

impl ListLeadsArgs {
    pub fn bounded(self) -> Self {
        Self { limit: if self.limit == 0 || self.limit > 100 { 100 } else { self.limit }, stage: self.stage }
    }
}

#[derive(Debug, Serialize)]
pub struct LeadDto {
    pub id: String,
    pub stage: Stage,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    New,
    Qualified,
    Contacted,
}

/// Outcome of a use-case invocation, before it becomes a ToolOutcome.
#[derive(Debug)]
pub enum Outcome<T> {
    Ok(T),
    Forbidden(String),
    NotFound,
    Conflict(String),
}

type ListLeads = dyn Fn(&RequestContext, &ListLeadsArgs) -> Outcome<Vec<LeadDto>> + Sync + Send;

pub struct LeadsGetTool {
    pub use_case: std::sync::Arc<ListLeads>,
}

#[async_trait::async_trait]
impl ToolHandler for LeadsGetTool {
    async fn call(&self, ctx: &RequestContext, args: serde_json::Value) -> ToolOutcome {
        let a: ListLeadsArgs = match serde_json::from_value(args) {
            Ok(a) => a,
            Err(e) => return ToolOutcome::invalid(e.to_string()),
        };
        match (self.use_case)(ctx, &a.bounded()) {
            Outcome::Ok(leads) => match serde_json::to_string(&leads) {
                Ok(json) => ToolOutcome::ok(json),
                Err(e) => ToolOutcome::invalid(e.to_string()),
            },
            Outcome::Forbidden(p) => ToolOutcome::forbidden(p),
            Outcome::NotFound => ToolOutcome::not_found(),
            Outcome::Conflict(r) => ToolOutcome::conflict(r),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveStageArgs {
    pub lead_id: String,
    pub stage: Stage,
    pub expected_version: u64,
}

#[derive(Debug, Serialize)]
pub struct MovedLeadDto {
    pub id: String,
    pub stage: Stage,
    pub version: u64,
}

type MoveLeadStage =
    dyn Fn(&RequestContext, &MoveStageArgs, Option<String>) -> Outcome<MovedLeadDto> + Sync + Send;

pub struct FunnelsMcp {
    pub list_leads: std::sync::Arc<ListLeads>,
}

impl ToolProvider for FunnelsMcp {
    fn register(&self, registry: &mut ToolRegistry) {
        registry.add(
            ToolSpec {
                name: "funnels_leads_get",
                namespace: "funnels",
                summary: "List leads in one stage.",
                description: "Returns the caller's tenant leads currently in the given \
                              stage, oldest first, with at most 100 items per call.",
                input_schema: String::from("urn:funnels:leads.get:input:v1"),
                output_schema: String::from("urn:funnels:leads.get:output:v1"),
                required_permission: FUNNELS_LEADS_READ,
                effect_class: EffectClass::Read,
                idempotency: IdempotencyMode::None,
                sensitivity: Sensitivity::Confidential,
                untrusted_output: false,
                timeout: Duration::from_secs(5),
                cost: CostClass::None,
            },
            std::sync::Arc::new(LeadsGetTool { use_case: self.list_leads.clone() }),
        );
    }
}
