import { Form, Head, Link, usePage } from '@inertiajs/react';

import type { SharedProps } from '../../types';

type Task = {
    id: number;
    title: string;
    description: string | null;
    completed: boolean;
};

type Weather = {
    temperature: number;
    high: number;
    low: number;
    description: string;
    icon: string;
} | null;

type Props = {
    tasks: Task[];
    weather: Weather;
};

export default function Index({ tasks, weather }: Props) {
    const { auth } = usePage<SharedProps>().props;

    return (
        <>
            <Head title="Tasks" />
            <main className="mx-auto max-w-xl px-4 py-10">
                <div className="flex items-center justify-between gap-3">
                    <h1 className="text-2xl font-bold text-neutral-900">Tasks</h1>
                    <div className="flex items-center gap-3 text-sm text-neutral-500">
                        {auth.user && <span>{auth.user.name}</span>}
                        <Link href="/settings/two-factor" className="text-neutral-900 underline">
                            Security
                        </Link>
                        <Form action="/logout" method="post">
                            <button type="submit" className="text-neutral-900 underline">
                                Log out
                            </button>
                        </Form>
                    </div>
                </div>
                {weather && (
                    <p className="mt-1 text-sm text-neutral-500">
                        {weather.icon} Tokyo {Math.round(weather.temperature)}°C · {weather.description} · H:
                        {Math.round(weather.high)}° L:
                        {Math.round(weather.low)}°
                    </p>
                )}

                <Form action="/tasks" method="post" resetOnSuccess className="mt-6">
                    {({ errors, processing }) => (
                        <div>
                            <div className="flex gap-2">
                                <label htmlFor="task-title" className="sr-only">
                                    Task title
                                </label>
                                <input
                                    id="task-title"
                                    type="text"
                                    name="title"
                                    placeholder="Add a new task"
                                    aria-invalid={Boolean(errors.title)}
                                    aria-describedby={errors.title ? 'task-title-error' : undefined}
                                    className="flex-1 rounded-md border border-neutral-300 px-3 py-2 text-sm focus:border-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900"
                                />
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-md bg-neutral-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                                >
                                    Add
                                </button>
                            </div>
                            {errors.title && (
                                <p id="task-title-error" className="mt-2 text-sm text-red-600">
                                    {errors.title}
                                </p>
                            )}

                            <label htmlFor="task-description" className="sr-only">
                                Task description
                            </label>
                            <textarea
                                id="task-description"
                                name="description"
                                rows={2}
                                placeholder="Description (optional)"
                                aria-invalid={Boolean(errors.description)}
                                aria-describedby={errors.description ? 'task-description-error' : undefined}
                                className="mt-2 w-full rounded-md border border-neutral-300 px-3 py-2 text-sm focus:border-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900"
                            />
                            {errors.description && (
                                <p id="task-description-error" className="mt-2 text-sm text-red-600">
                                    {errors.description}
                                </p>
                            )}
                        </div>
                    )}
                </Form>

                <ul className="mt-6 divide-y divide-neutral-200 border-t border-b border-neutral-200">
                    {tasks.map((task) => (
                        <li key={task.id} className="flex items-center justify-between gap-3 py-3">
                            <Form action={`/tasks/${task.id}`} method="patch">
                                <button
                                    type="submit"
                                    aria-pressed={task.completed}
                                    className={`text-left text-sm ${
                                        task.completed ? 'text-neutral-400 line-through' : 'text-neutral-900'
                                    }`}
                                >
                                    <span aria-hidden="true">{task.completed ? '🙆 ' : ' '}</span>
                                    {task.title}
                                    {task.description && (
                                        <span className="mt-1 block text-xs text-neutral-500">{task.description}</span>
                                    )}
                                </button>
                            </Form>

                            <Form action={`/tasks/${task.id}`} method="delete">
                                <button
                                    type="submit"
                                    aria-label={`Delete ${task.title}`}
                                    className="text-xs text-red-600 hover:underline"
                                >
                                    Delete
                                </button>
                            </Form>
                        </li>
                    ))}
                </ul>
            </main>
        </>
    );
}
