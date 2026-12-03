import { router } from '@inertiajs/react';
import { useState } from 'react';

import { AppLayout } from '../../layouts/AppLayout';
import type { ReportBatchRecord } from '../../types/ironreport';

interface BatchesProps {
    batches: ReportBatchRecord[];
}

type StatusFilter = 'all' | 'completed' | 'active' | 'failed';

function badgeStyle(status: string): string {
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

export default function BatchesIndex({ batches }: BatchesProps) {
    const [filter, setFilter] = useState<StatusFilter>('all');

    const filtered = batches.filter((batch) => {
        if (filter === 'all') {
            return true;
        }
        if (filter === 'active') {
            return batch.status === 'queued' || batch.status === 'processing';
        }
        return batch.status === filter;
    });

    const tabs: { key: StatusFilter; label: string }[] = [
        { key: 'all', label: `All (${batches.length})` },
        {
            key: 'completed',
            label: `Completed (${batches.filter((b) => b.status === 'completed').length})`,
        },
        {
            key: 'active',
            label: `Queued / Processing (${batches.filter((b) => b.status === 'queued' || b.status === 'processing').length})`,
        },
        {
            key: 'failed',
            label: `Failed (${batches.filter((b) => b.status === 'failed').length})`,
        },
    ];

    return (
        <AppLayout title="Batch Monitor">
            <div className="flex flex-col gap-6">
                <div className="flex flex-col justify-between gap-4 sm:flex-row sm:items-end">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight text-slate-900">Batch Job Monitor</h1>
                        <p className="mt-1 text-sm text-slate-600">
                            Track asynchronous bulk PDF compilation jobs, S3/ZIP outputs, and worker errors.
                        </p>
                    </div>

                    <button
                        type="button"
                        onClick={() => router.reload({ only: ['batches'] })}
                        className="inline-flex items-center rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-100"
                    >
                        Refresh Status
                    </button>
                </div>

                <div className="flex flex-wrap items-center gap-2">
                    {tabs.map((tab) => (
                        <button
                            key={tab.key}
                            type="button"
                            onClick={() => setFilter(tab.key)}
                            className={`rounded-lg px-3 py-1.5 text-xs font-medium transition ${
                                filter === tab.key
                                    ? 'bg-slate-900 text-white'
                                    : 'border border-slate-200 bg-white text-slate-600 hover:bg-slate-100'
                            }`}
                        >
                            {tab.label}
                        </button>
                    ))}
                </div>

                <div className="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-xs">
                    {filtered.length === 0 ? (
                        <div className="px-6 py-12 text-center text-sm text-slate-500">
                            No batches match the selected filter.
                        </div>
                    ) : (
                        <div className="overflow-x-auto">
                            <table className="min-w-full divide-y divide-slate-200 text-left text-sm">
                                <thead className="bg-slate-50 text-xs font-medium tracking-wider text-slate-500 uppercase">
                                    <tr>
                                        <th className="px-6 py-3">Batch ID</th>
                                        <th className="px-6 py-3">Organization</th>
                                        <th className="px-6 py-3">Template</th>
                                        <th className="px-6 py-3">Progress</th>
                                        <th className="px-6 py-3">Status</th>
                                        <th className="px-6 py-3">Output / Error</th>
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-slate-100 bg-white">
                                    {filtered.map((batch) => {
                                        const pct =
                                            batch.total_items > 0
                                                ? Math.round((batch.completed_items / batch.total_items) * 100)
                                                : 0;

                                        return (
                                            <tr key={batch.id} className="hover:bg-slate-50/70">
                                                <td className="px-6 py-3.5 font-mono text-xs font-semibold text-slate-900">
                                                    {batch.batch_id}
                                                </td>
                                                <td className="px-6 py-3.5 text-xs text-slate-600">
                                                    {batch.organization_id}
                                                </td>
                                                <td className="px-6 py-3.5 font-mono text-xs text-slate-700">
                                                    {batch.template_id}
                                                    {batch.bundle_as_zip && (
                                                        <span className="ml-1.5 rounded bg-slate-100 px-1.5 py-0.5 text-[10px] font-medium text-slate-600">
                                                            ZIP
                                                        </span>
                                                    )}
                                                </td>
                                                <td className="px-6 py-3.5">
                                                    <div className="flex items-center gap-2.5">
                                                        <div className="h-2 w-24 overflow-hidden rounded-full bg-slate-200">
                                                            <div
                                                                className={`h-full rounded-full ${
                                                                    batch.status === 'failed'
                                                                        ? 'bg-rose-500'
                                                                        : 'bg-sky-600'
                                                                }`}
                                                                style={{ width: `${pct}%` }}
                                                            />
                                                        </div>
                                                        <span className="font-mono text-xs tabular-nums text-slate-600">
                                                            {batch.completed_items}/{batch.total_items} ({pct}%)
                                                        </span>
                                                    </div>
                                                </td>
                                                <td className="px-6 py-3.5">
                                                    <span
                                                        className={`inline-flex rounded-full px-2.5 py-0.5 text-xs font-medium ring-1 ring-inset ${badgeStyle(batch.status)}`}
                                                    >
                                                        {batch.status}
                                                    </span>
                                                </td>
                                                <td className="max-w-xs truncate px-6 py-3.5 font-mono text-xs text-slate-500">
                                                    {batch.error_message ? (
                                                        <span title={batch.error_message} className="text-rose-700">
                                                            {batch.error_message}
                                                        </span>
                                                    ) : (
                                                        (batch.output_path ?? '—')
                                                    )}
                                                </td>
                                            </tr>
                                        );
                                    })}
                                </tbody>
                            </table>
                        </div>
                    )}
                </div>
            </div>
        </AppLayout>
    );
}
