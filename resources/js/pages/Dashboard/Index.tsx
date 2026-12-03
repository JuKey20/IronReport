import { Link } from '@inertiajs/react';

import { AppLayout } from '../../layouts/AppLayout';
import type { DashboardStats, EngineInfo, ReportBatchRecord } from '../../types/ironreport';

interface DashboardProps {
    stats: DashboardStats;
    engine: EngineInfo;
    templates: string[];
    recentBatches: ReportBatchRecord[];
}

function statusBadgeClass(status: string): string {
    switch (status) {
        case 'completed':
            return 'bg-emerald-50 text-emerald-700 ring-emerald-600/20';
        case 'failed':
            return 'bg-rose-50 text-rose-700 ring-rose-600/20';
        case 'processing':
            return 'bg-sky-50 text-sky-700 ring-sky-600/20';
        default:
            return 'bg-amber-50 text-amber-700 ring-amber-600/20';
    }
}

export default function DashboardIndex({ stats, engine, templates, recentBatches }: DashboardProps) {
    const statCards = [
        { label: 'Total Batches', value: stats.total_batches, tone: 'text-slate-900' },
        { label: 'Completed', value: stats.completed_batches, tone: 'text-emerald-700' },
        { label: 'Queued / Processing', value: stats.active_batches, tone: 'text-sky-700' },
        { label: 'Failed', value: stats.failed_batches, tone: 'text-rose-700' },
    ];

    return (
        <AppLayout title="Overview">
            <div className="flex flex-col gap-8">
                <div className="flex flex-col justify-between gap-4 sm:flex-row sm:items-end">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight text-slate-900">Engine Overview</h1>
                        <p className="mt-1 text-sm text-slate-600">
                            Sub-100ms Typst PDF rendering, PDF/A archival export, and Rayon parallel batch compilation.
                        </p>
                    </div>
                    <div className="flex items-center gap-3">
                        <Link
                            href="/playground"
                            className="inline-flex items-center rounded-lg bg-slate-900 px-4 py-2 text-sm font-medium text-white shadow-xs transition hover:bg-slate-800"
                        >
                            Open Template Playground
                        </Link>
                        <Link
                            href="/batches"
                            className="inline-flex items-center rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-100"
                        >
                            Monitor Batches
                        </Link>
                    </div>
                </div>

                <section className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    {statCards.map((card) => (
                        <div key={card.label} className="rounded-xl border border-slate-200 bg-white p-5 shadow-xs">
                            <p className="text-xs font-medium tracking-wide text-slate-500 uppercase">{card.label}</p>
                            <p className={`mt-2 text-3xl font-semibold tabular-nums ${card.tone}`}>{card.value}</p>
                        </div>
                    ))}
                </section>

                <section className="grid grid-cols-1 gap-6 lg:grid-cols-3">
                    <div className="rounded-xl border border-slate-200 bg-white p-6 shadow-xs lg:col-span-2">
                        <div className="flex items-center justify-between gap-4">
                            <div>
                                <h2 className="text-base font-semibold text-slate-900">Compiled Typst Templates</h2>
                                <p className="text-xs text-slate-500">
                                    Sandboxed under <code className="font-mono">templates/</code>
                                </p>
                            </div>
                            <span className="rounded-full bg-slate-100 px-2.5 py-1 text-xs font-medium text-slate-700">
                                {templates.length} available
                            </span>
                        </div>

                        <div className="mt-4 grid grid-cols-1 gap-3 sm:grid-cols-2">
                            {templates.map((templateId) => (
                                <div
                                    key={templateId}
                                    className="flex items-center justify-between gap-3 rounded-lg border border-slate-200 bg-slate-50/70 px-4 py-3"
                                >
                                    <div>
                                        <p className="font-mono text-sm font-semibold text-slate-900">{templateId}</p>
                                        <p className="text-xs text-slate-500">{templateId}.typ</p>
                                    </div>
                                    <Link
                                        href={`/playground?template=${encodeURIComponent(templateId)}`}
                                        className="rounded-md border border-slate-300 bg-white px-2.5 py-1 text-xs font-medium text-slate-700 transition hover:border-slate-400 hover:text-slate-950"
                                    >
                                        Preview
                                    </Link>
                                </div>
                            ))}
                        </div>
                    </div>

                    <div className="rounded-xl border border-slate-200 bg-white p-6 shadow-xs">
                        <h2 className="text-base font-semibold text-slate-900">Runtime Configuration</h2>
                        <dl className="mt-4 flex flex-col gap-3 text-sm">
                            <div className="flex items-center justify-between border-b border-slate-100 pb-2.5">
                                <dt className="text-slate-500">Rayon Render Threads</dt>
                                <dd className="font-mono font-semibold text-slate-900">{engine.worker_threads}</dd>
                            </div>
                            <div className="flex items-center justify-between border-b border-slate-100 pb-2.5">
                                <dt className="text-slate-500">Max Payload Limit</dt>
                                <dd className="font-mono font-semibold text-slate-900">{engine.max_payload_mb} MB</dd>
                            </div>
                            <div className="flex items-center justify-between border-b border-slate-100 pb-2.5">
                                <dt className="text-slate-500">Storage Disk</dt>
                                <dd className="font-mono font-semibold text-slate-900">{engine.storage_disk}</dd>
                            </div>
                            <div className="flex items-center justify-between">
                                <dt className="text-slate-500">Redis Stream</dt>
                                <dd className="font-mono font-semibold text-slate-900">{engine.redis_stream}</dd>
                            </div>
                        </dl>
                    </div>
                </section>

                <section className="rounded-xl border border-slate-200 bg-white shadow-xs">
                    <div className="flex items-center justify-between border-b border-slate-200 px-6 py-4">
                        <h2 className="text-base font-semibold text-slate-900">Recent Batches</h2>
                        <Link href="/batches" className="text-xs font-medium text-sky-700 hover:text-sky-900">
                            View all batches →
                        </Link>
                    </div>

                    {recentBatches.length === 0 ? (
                        <div className="px-6 py-10 text-center text-sm text-slate-500">
                            No bulk report batches recorded yet. Dispatch a batch via{' '}
                            <code className="font-mono text-slate-700">POST /api/v1/render/batches</code> or Redis
                            Stream <code className="font-mono">{engine.redis_stream}</code>.
                        </div>
                    ) : (
                        <div className="overflow-x-auto">
                            <table className="min-w-full divide-y divide-slate-200 text-left text-sm">
                                <thead className="bg-slate-50 text-xs font-medium tracking-wider text-slate-500 uppercase">
                                    <tr>
                                        <th className="px-6 py-3">Batch ID</th>
                                        <th className="px-6 py-3">Template</th>
                                        <th className="px-6 py-3">Progress</th>
                                        <th className="px-6 py-3">Status</th>
                                        <th className="px-6 py-3">Output</th>
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-slate-100 bg-white">
                                    {recentBatches.map((batch) => (
                                        <tr key={batch.id} className="hover:bg-slate-50/70">
                                            <td className="px-6 py-3 font-mono text-xs font-medium text-slate-900">
                                                {batch.batch_id}
                                            </td>
                                            <td className="px-6 py-3 font-mono text-xs text-slate-700">
                                                {batch.template_id}
                                            </td>
                                            <td className="px-6 py-3 tabular-nums text-slate-700">
                                                {batch.completed_items} / {batch.total_items}
                                            </td>
                                            <td className="px-6 py-3">
                                                <span
                                                    className={`inline-flex rounded-full px-2.5 py-0.5 text-xs font-medium ring-1 ring-inset ${statusBadgeClass(batch.status)}`}
                                                >
                                                    {batch.status}
                                                </span>
                                            </td>
                                            <td className="max-w-xs truncate px-6 py-3 font-mono text-xs text-slate-500">
                                                {batch.output_path ?? batch.error_message ?? '—'}
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}
                </section>
            </div>
        </AppLayout>
    );
}
