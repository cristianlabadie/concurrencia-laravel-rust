export type ReportStatus = 'queued' | 'running' | 'completed';

export interface Report {
    id: number;
    name: string;
    status: ReportStatus;
    progress: number;
    started_at: string | null;
    finished_at: string | null;
    created_at: string;
}
