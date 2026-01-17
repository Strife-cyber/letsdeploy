<?php

namespace App\Http\Controllers;

use App\Models\Project;
use App\Http\Requests\StoreProjectRequest;
use App\Http\Requests\UpdateProjectRequest;

class ProjectController extends Controller
{
    /**
     * Display a listing of the resource.
     */
    public function index()
    {
        $projects = request()->user()->projects()
            ->with(['repository']) // Eager load relationships
            ->latest()
            ->paginate(10);

        return \Inertia\Inertia::render('Projects/Index', [
            'projects' => \App\Http\Resources\ProjectResource::collection($projects),
        ]);
    }

    /**
     * Show the form for creating a new resource.
     */
    public function create()
    {
        return \Inertia\Inertia::render('Projects/Create');
    }

    /**
     * Store a newly created resource in storage.
     */
    public function store(StoreProjectRequest $request)
    {
        $validated = $request->validated();
        $user = $request->user();

        // Check if user has a plan (this might be handled by middleware or policy later)
        if (! $user->plan) {
            abort(403, 'You must have an active plan to create a project.');
        }

        // Create Project
        $project = \App\Models\Project::create([
            'user_id' => $user->id,
            'plan_id' => $user->plan_id,
            'name' => $validated['name'],
            'type' => $validated['type'],
            'stack' => $validated['stack'],
            // Subdomain logic could be auto-generated later
            'subdomain' => \Illuminate\Support\Str::slug($validated['name']).'-'.\Illuminate\Support\Str::random(6),
            'status' => \App\Enums\ProjectStatus::Pending,
            'database_type' => $validated['database_type'] ?? null,
        ]);

        // Create Repository
        $project->repository()->create([
            'url' => $validated['repository_url'],
            'branch' => $validated['branch'] ?? 'main',
            'provider' => \App\Enums\RepositoryProvider::GitHub, // Defaulting for now
        ]);

        // Dispatch Deployment Job
        \App\Jobs\DeployProject::dispatch($project);

        return redirect()->route('dashboard')->with('success', 'Project created successfully.');
    }

    /**
     * Display the specified resource.
     */
    public function show(Project $project)
    {
        // Allow Owner OR Members
        $hasAccess = $project->user_id === request()->user()->id || 
                     $project->members()->where('user_id', request()->user()->id)->exists();

        if (! $hasAccess) {
            abort(403);
        }
        
        $project->load(['repository', 'members']);

        return \Inertia\Inertia::render('Projects/Show', [
            'project' => new \App\Http\Resources\ProjectResource($project),
        ]);
    }

    /**
     * Show the form for editing the specified resource.
     */
    public function edit(Project $project)
    {
        //
    }

    /**
     * Update the specified resource in storage.
     */
    public function update(UpdateProjectRequest $request, Project $project)
    {
        //
    }

    /**
     * Remove the specified resource from storage.
     */
    public function destroy(Project $project)
    {
        // Only Owner can delete
        if ($project->user_id !== request()->user()->id) {
            abort(403, 'Only the project owner can delete this project.');
        }

        $project->delete();

        return redirect()->route('dashboard')->with('success', 'Project deleted successfully.');
    }

    public function logs(Project $project)
    {
        $hasAccess = $project->user_id === request()->user()->id || 
                     $project->members()->where('user_id', request()->user()->id)->exists();

        if (! $hasAccess) {
            abort(403);
        }

        // Logic to retrieve logs (e.g., from DB, Redis, or read from file system if mounted)
        // For MVP, returning a placeholder or empty array
        $logs = [
            ['timestamp' => now()->subMinutes(5)->toIso8601String(), 'level' => 'INFO', 'message' => 'Deployment started'],
            ['timestamp' => now()->subMinutes(4)->toIso8601String(), 'level' => 'INFO', 'message' => 'Cloning repository...'],
            ['timestamp' => now()->subMinutes(2)->toIso8601String(), 'level' => 'INFO', 'message' => 'Build successful'],
            ['timestamp' => now()->toIso8601String(), 'level' => 'INFO', 'message' => 'Application running on port 80'],
        ];

        return \Inertia\Inertia::render('Projects/Logs', [
            'project' => new \App\Http\Resources\ProjectResource($project),
            'logs' => $logs,
        ]);
    }
}
