import { Link, useForm } from '@inertiajs/react';
import { type FormEvent } from 'react';

export default function Login() {
    const form = useForm({
        email: '',
        password: '',
    });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/login');
    }

    return (
        <main className="mx-auto flex min-h-screen max-w-md items-center px-4 py-10">
            <section className="w-full rounded-2xl border border-orange-200 bg-white p-6 shadow-sm">
                <p className="text-sm font-semibold uppercase tracking-[0.2em] text-orange-700">Administration</p>
                <h1 className="mt-2 text-3xl font-bold text-zinc-900">Sign in</h1>

                <form onSubmit={submit} className="mt-6 space-y-4">
                    <div>
                        <label htmlFor="email" className="block text-sm font-medium text-zinc-800">
                            Email
                        </label>
                        <input
                            id="email"
                            type="email"
                            autoComplete="username"
                            required
                            value={form.data.email}
                            onChange={(event) => form.setData('email', event.target.value)}
                            className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                        />
                        {form.errors.email && <p className="mt-1 text-sm text-red-700">{form.errors.email}</p>}
                    </div>
                    <div>
                        <label htmlFor="password" className="block text-sm font-medium text-zinc-800">
                            Password
                        </label>
                        <input
                            id="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            value={form.data.password}
                            onChange={(event) => form.setData('password', event.target.value)}
                            className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                        />
                    </div>
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="min-h-11 w-full rounded-md bg-orange-700 px-4 font-semibold text-white disabled:opacity-50"
                    >
                        {form.processing ? 'Signing in…' : 'Sign in'}
                    </button>
                </form>

                <Link href="/" className="mt-5 inline-block text-sm font-semibold text-orange-800 underline">
                    Back to restaurants
                </Link>
            </section>
        </main>
    );
}
