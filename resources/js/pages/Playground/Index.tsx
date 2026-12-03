import { useEffect, useState } from 'react';

import { AppLayout } from '../../layouts/AppLayout';

interface PlaygroundProps {
    templates: string[];
    presets: Record<string, unknown>;
}

interface RenderMeta {
    pages: string;
    durationMs: string;
    fingerprint: string;
    documentId: string;
    pdfStandard: string;
}

function readXsrfToken(): string | null {
    if (typeof document === 'undefined') {
        return null;
    }

    const match = document.cookie.split('; ').find((row) => row.startsWith('XSRF-TOKEN='));

    return match ? decodeURIComponent(match.split('=').slice(1).join('=')) : null;
}

function initialTemplate(templates: string[]): string {
    if (typeof window !== 'undefined') {
        const param = new URLSearchParams(window.location.search).get('template');
        if (param && templates.includes(param)) {
            return param;
        }
    }

    return templates[0] ?? 'audit_lha_summary';
}

export default function PlaygroundIndex({ templates, presets }: PlaygroundProps) {
    const [templateId, setTemplateId] = useState<string>(() => initialTemplate(templates));
    const [pdfStandard, setPdfStandard] = useState<string>('pdf-a-2b');
    const [jsonInput, setJsonInput] = useState<string>(() => {
        const initial = initialTemplate(templates);
        const preset = presets[initial] ?? { data: {} };
        return JSON.stringify(preset, null, 2);
    });
    const [rendering, setRendering] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const [previewUrl, setPreviewUrl] = useState<string | null>(null);
    const [meta, setMeta] = useState<RenderMeta | null>(null);

    useEffect(() => {
        return () => {
            if (previewUrl) {
                URL.revokeObjectURL(previewUrl);
            }
        };
    }, [previewUrl]);

    const handleTemplateChange = (nextTemplate: string) => {
        setTemplateId(nextTemplate);
        const preset = presets[nextTemplate] ?? { data: {} };
        setJsonInput(JSON.stringify(preset, null, 2));
        setError(null);
    };

    const handleRender = async () => {
        setError(null);

        let parsed: Record<string, unknown>;
        try {
            parsed = JSON.parse(jsonInput) as Record<string, unknown>;
        } catch (err) {
            setError(err instanceof Error ? `Invalid JSON: ${err.message}` : 'Invalid JSON payload.');
            return;
        }

        setRendering(true);

        try {
            const xsrf = readXsrfToken();
            const headers: Record<string, string> = {
                'Content-Type': 'application/json',
                Accept: 'application/pdf, application/json',
            };
            if (xsrf) {
                headers['X-XSRF-TOKEN'] = xsrf;
            }

            const body = {
                template_id: templateId,
                pdf_standard: pdfStandard,
                document_metadata: parsed.document_metadata ?? undefined,
                layout_options: parsed.layout_options ?? undefined,
                assets: parsed.assets ?? undefined,
                data: parsed.data ?? parsed,
            };

            const response = await fetch('/playground/render', {
                method: 'POST',
                headers,
                credentials: 'same-origin',
                body: JSON.stringify(body),
            });

            if (!response.ok) {
                const errPayload = (await response.json().catch(() => null)) as {
                    message?: string;
                } | null;
                setError(errPayload?.message ?? `Render failed with HTTP ${response.status}`);
                return;
            }

            const blob = await response.blob();
            const nextUrl = URL.createObjectURL(blob);

            setPreviewUrl((prev) => {
                if (prev) {
                    URL.revokeObjectURL(prev);
                }
                return nextUrl;
            });

            setMeta({
                pages: response.headers.get('x-ironreport-pages') ?? '—',
                durationMs: response.headers.get('x-ironreport-duration-ms') ?? '—',
                fingerprint: response.headers.get('x-ironreport-fingerprint') ?? '—',
                documentId: response.headers.get('x-ironreport-document-id') ?? '—',
                pdfStandard: response.headers.get('x-ironreport-pdf-standard') ?? pdfStandard,
            });
        } catch (err) {
            setError(err instanceof Error ? err.message : 'Network error during render.');
        } finally {
            setRendering(false);
        }
    };

    const handleFormatJson = () => {
        try {
            const parsed = JSON.parse(jsonInput) as unknown;
            setJsonInput(JSON.stringify(parsed, null, 2));
            setError(null);
        } catch (err) {
            setError(err instanceof Error ? `Invalid JSON: ${err.message}` : 'Invalid JSON.');
        }
    };

    return (
        <AppLayout title="Template Playground">
            <div className="flex flex-col gap-6">
                <div className="flex flex-col justify-between gap-4 sm:flex-row sm:items-end">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight text-slate-900">Template Playground</h1>
                        <p className="mt-1 text-sm text-slate-600">
                            Test Typst templates with live JSON payloads, PDF/A standards, and instant binary preview.
                        </p>
                    </div>

                    <div className="flex items-center gap-3">
                        <button
                            type="button"
                            onClick={handleFormatJson}
                            className="rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-100"
                        >
                            Format JSON
                        </button>
                        <button
                            type="button"
                            disabled={rendering}
                            onClick={() => void handleRender()}
                            className="rounded-lg bg-slate-900 px-4 py-2 text-sm font-medium text-white shadow-xs transition hover:bg-slate-800 disabled:cursor-not-allowed disabled:opacity-60"
                        >
                            {rendering ? 'Compiling PDF...' : 'Render PDF'}
                        </button>
                    </div>
                </div>

                {error && (
                    <div
                        role="alert"
                        className="rounded-lg border border-rose-200 bg-rose-50 px-4 py-3 text-sm text-rose-800"
                    >
                        {error}
                    </div>
                )}

                <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
                    <div className="flex flex-col gap-4 rounded-xl border border-slate-200 bg-white p-5 shadow-xs">
                        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                            <label className="flex flex-col gap-1.5 text-xs font-medium text-slate-700">
                                Template
                                <select
                                    value={templateId}
                                    onChange={(e) => handleTemplateChange(e.target.value)}
                                    className="rounded-lg border border-slate-300 bg-white px-3 py-2 font-mono text-sm text-slate-900 focus:border-slate-900 focus:outline-none"
                                >
                                    {templates.map((tpl) => (
                                        <option key={tpl} value={tpl}>
                                            {tpl}
                                        </option>
                                    ))}
                                </select>
                            </label>

                            <label className="flex flex-col gap-1.5 text-xs font-medium text-slate-700">
                                PDF Standard
                                <select
                                    value={pdfStandard}
                                    onChange={(e) => setPdfStandard(e.target.value)}
                                    className="rounded-lg border border-slate-300 bg-white px-3 py-2 font-mono text-sm text-slate-900 focus:border-slate-900 focus:outline-none"
                                >
                                    <option value="standard">standard (PDF 1.7)</option>
                                    <option value="pdf-a-2b">pdf-a-2b (Archival)</option>
                                    <option value="pdf-a-3b">pdf-a-3b (Archival)</option>
                                </select>
                            </label>
                        </div>

                        <label className="flex flex-1 flex-col gap-1.5 text-xs font-medium text-slate-700">
                            JSON Payload
                            <textarea
                                value={jsonInput}
                                onChange={(e) => setJsonInput(e.target.value)}
                                spellCheck={false}
                                rows={22}
                                className="w-full flex-1 rounded-lg border border-slate-300 bg-slate-950 p-4 font-mono text-xs leading-relaxed text-slate-100 focus:border-sky-500 focus:outline-none"
                            />
                        </label>
                    </div>

                    <div className="flex flex-col gap-4 rounded-xl border border-slate-200 bg-white p-5 shadow-xs">
                        <div className="flex items-center justify-between gap-4">
                            <h2 className="text-sm font-semibold text-slate-900">Live PDF Preview</h2>
                            {previewUrl && (
                                <a
                                    href={previewUrl}
                                    download={`${templateId}.pdf`}
                                    className="rounded-md border border-slate-300 bg-white px-3 py-1.5 text-xs font-medium text-slate-700 transition hover:bg-slate-100"
                                >
                                    Download PDF
                                </a>
                            )}
                        </div>

                        {meta && (
                            <div className="grid grid-cols-3 gap-2 rounded-lg border border-slate-200 bg-slate-50 p-3 text-xs">
                                <div>
                                    <span className="block text-slate-500">Render Time</span>
                                    <span className="font-mono font-semibold text-slate-900">{meta.durationMs} ms</span>
                                </div>
                                <div>
                                    <span className="block text-slate-500">Pages / Standard</span>
                                    <span className="font-mono font-semibold text-slate-900">
                                        {meta.pages}p · {meta.pdfStandard}
                                    </span>
                                </div>
                                <div className="min-w-0">
                                    <span className="block text-slate-500">SHA-256</span>
                                    <span
                                        title={meta.fingerprint}
                                        className="block truncate font-mono font-semibold text-slate-900"
                                    >
                                        {meta.fingerprint}
                                    </span>
                                </div>
                            </div>
                        )}

                        {previewUrl ? (
                            <iframe
                                title="Rendered PDF Preview"
                                src={previewUrl}
                                className="h-[540px] w-full rounded-lg border border-slate-200 bg-slate-100"
                            />
                        ) : (
                            <div className="flex h-[540px] flex-col items-center justify-center gap-2 rounded-lg border border-dashed border-slate-300 bg-slate-50 text-center">
                                <p className="text-sm font-medium text-slate-700">No PDF rendered yet</p>
                                <p className="max-w-xs text-xs text-slate-500">
                                    Click <strong>Render PDF</strong> to compile the selected Typst template and preview
                                    the binary output here.
                                </p>
                            </div>
                        )}
                    </div>
                </div>
            </div>
        </AppLayout>
    );
}
