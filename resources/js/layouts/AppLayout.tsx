import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface AppLayoutProps {
    title: string;
    children: ReactNode;
}

const NAV_ITEMS = [
    { href: '/dashboard', label: 'Overview' },
    { href: '/playground', label: 'Template Playground' },
    { href: '/batches', label: 'Batch Monitor' },
];

export function AppLayout({ title, children }: AppLayoutProps) {
    const { url } = usePage();

    return (
        <div className="min-h-screen bg-slate-50 text-slate-900">
            <Head title={`${title} — IronReport Engine`} />

            <header className="sticky top-0 z-20 border-b border-slate-200 bg-slate-950 text-white">
                <div className="mx-auto flex max-w-7xl items-center justify-between gap-6 px-4 py-3.5 sm:px-6 lg:px-8">
                    <div className="flex items-center gap-8">
                        <Link href="/dashboard" className="flex items-center gap-2.5">
                            <span className="inline-flex h-8 w-8 items-center justify-center rounded-lg bg-sky-500/20 text-sm font-bold text-sky-400 ring-1 ring-sky-400/30">
                                IR
                            </span>
                            <div className="leading-tight">
                                <span className="block text-sm font-semibold tracking-tight text-white">
                                    IronReport Engine
                                </span>
                                <span className="block text-[11px] text-slate-400">Rust + Typst PDF Microservice</span>
                            </div>
                        </Link>

                        <nav aria-label="Main navigation" className="flex items-center gap-1">
                            {NAV_ITEMS.map((item) => {
                                const isActive = url.startsWith(item.href);
                                return (
                                    <Link
                                        key={item.href}
                                        href={item.href}
                                        className={`rounded-md px-3 py-1.5 text-sm font-medium transition ${
                                            isActive
                                                ? 'bg-slate-800 text-white'
                                                : 'text-slate-300 hover:bg-slate-900 hover:text-white'
                                        }`}
                                    >
                                        {item.label}
                                    </Link>
                                );
                            })}
                        </nav>
                    </div>

                    <div className="hidden items-center gap-3 text-xs text-slate-300 sm:flex">
                        <span className="inline-flex items-center gap-1.5 rounded-full bg-emerald-500/15 px-2.5 py-1 font-medium text-emerald-300 ring-1 ring-emerald-500/30">
                            <span className="h-1.5 w-1.5 rounded-full bg-emerald-400" />
                            Engine Ready
                        </span>
                        <a
                            href="/metrics"
                            target="_blank"
                            rel="noreferrer"
                            className="rounded-md border border-slate-700 px-2.5 py-1 font-mono text-slate-300 transition hover:border-slate-500 hover:text-white"
                        >
                            /metrics
                        </a>
                    </div>
                </div>
            </header>

            <main className="mx-auto max-w-7xl px-4 py-8 sm:px-6 lg:px-8">{children}</main>
        </div>
    );
}
