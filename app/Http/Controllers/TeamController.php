<?php

namespace App\Http\Controllers;

use Illuminate\Http\Request;
use App\Models\Project;
use App\Models\User;
use Illuminate\Support\Facades\DB;
use Inertia\Inertia;

class TeamController extends Controller
{
    /**
     * Display a listing of the resource.
     */
    public function index()
    {
        $projects = request()->user()->projects()
            ->with(['members:id,name,email'])
            ->get()
            ->map(function ($project) {
                return [
                    'id' => $project->id,
                    'name' => $project->name,
                    'members' => $project->members->map(function ($member) {
                        return [
                            'id' => $member->id,
                            'name' => $member->name,
                            'email' => $member->email,
                            'avatar' => null, // Placeholder or use gravatar helper later
                            'role' => $member->pivot->role,
                        ];
                    }),
                ];
            });

        return Inertia::render('Teams/Index', [
            'projects' => $projects,
        ]);
    }

    /**
     * Store a newly created resource in storage.
     */
    public function store(Request $request)
    {
        $validated = $request->validate([
            'project_id' => 'required|exists:projects,id',
            'email' => 'required|email|exists:users,email',
            'role' => 'required|in:admin,editor,viewer',
        ]);

        $project = request()->user()->projects()->findOrFail($validated['project_id']);
        $userToAdd = User::where('email', $validated['email'])->firstOrFail();

        if ($project->members()->where('user_id', $userToAdd->id)->exists()) {
            return back()->withErrors(['email' => 'User is already a member of this project.']);
        }

        // Prevent adding yourself
        if ($userToAdd->id === request()->user()->id) {
             return back()->withErrors(['email' => 'You happen to be the owner. No need to invite yourself!']);
        }

        $project->members()->attach($userToAdd->id, ['role' => $validated['role']]);

        return back()->with('success', 'Team member invited successfully.');
    }

    /**
     * Remove the specified resource from storage.
     */
    public function destroy(string $id)
    {
        // Expecting ID to be project_id|user_id or passed via query params
        // Let's use Request input for clarity: project_id and user_id
        
        $request = request();
        $validated = $request->validate([
             'project_id' => 'required|exists:projects,id',
             'user_id' => 'required|exists:users,id',
        ]);

        $project = request()->user()->projects()->findOrFail($validated['project_id']);
        
        $project->members()->detach($validated['user_id']);

        return back()->with('success', 'Team member removed.');
    }
}
