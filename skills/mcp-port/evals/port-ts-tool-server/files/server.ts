// server.ts — the TS tool server to port. Registration with the host SDK,
// handlers carrying their own business logic, and string errors.
type ToolDef = {
  name: string;
  description: string;
  input: string[];
};

export type RunRecord = {
  id: string;
  name: string;
  status: "queued" | "running" | "succeeded" | "failed" | "cancelled";
  updatedAt: number;
};

export interface RunsStore {
  list(tenantId: number): Promise<RunRecord[]>;
  get(tenantId: number, runId: string): Promise<RunRecord | null>;
  cancel(
    tenantId: number,
    runId: string,
    actorId: number,
  ): Promise<RunRecord | null>;
}

export const TOOL_DEFS: ToolDef[] = [
  {
    name: "runs_get",
    description: "List the tenant's runs or fetch one by id.",
    input: ["runId?"],
  },
  {
    name: "runs_cancel",
    description:
      "Cancel a run. Clients retry this call on flaky networks, and multiple \
cancels of the same run must be harmless.",
    input: ["runId"],
  },
];

// The store is the "slice use case" the port should call through.
export function runsGet(store: RunsStore, tenantId: number, runId?: string) {
  if (runId === undefined) {
    return store.list(tenantId).then((runs) => ({ runs }));
  }
  return store.get(tenantId, runId).then((run) => {
    if (run === null) {
      throw new Error("run not found: " + runId);
    }
    const stale = Date.now() - run.updatedAt > 60 * 60 * 1000;
    return { run, staleHint: stale };
  });
}

export function runsCancel(store: RunsStore, tenantId: number, runId: string, actorId: number) {
  return store.get(tenantId, runId).then((run) => {
    if (run === null) {
      throw new Error("run not found: " + runId);
    }
    if (run.status === "succeeded" || run.status === "failed" || run.status === "cancelled") {
      return { run, note: "already finished" };
    }
    return store.cancel(tenantId, runId, actorId).then((cancelled) => {
      if (cancelled === null) {
        throw new Error("cancel failed: " + runId);
      }
      return { run: cancelled, note: "cancelled" };
    });
  });
}
