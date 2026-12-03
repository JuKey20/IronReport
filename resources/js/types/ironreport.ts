export interface ReportBatchRecord {
    id: number;
    batch_id: string;
    organization_id: string;
    template_id: string;
    status: string;
    total_items: number;
    completed_items: number;
    bundle_as_zip: boolean;
    storage_prefix: string | null;
    output_path: string | null;
    error_message: string | null;
    created_at: string;
    updated_at: string;
}

export interface DashboardStats {
    total_batches: number;
    completed_batches: number;
    active_batches: number;
    failed_batches: number;
}

export interface EngineInfo {
    worker_threads: number;
    max_payload_mb: number;
    redis_stream: string;
    storage_disk: string;
}
