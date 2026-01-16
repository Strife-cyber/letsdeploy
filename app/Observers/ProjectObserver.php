<?php

namespace App\Observers;

use App\Enums\ProjectMemberRole;
use App\Enums\ProjectStatus;
use App\Models\Project;
use App\Models\ProjectMember;
use Exception;

class ProjectObserver
{
    /**
     * Handle the project "creating" event.
     *
     * @throws Exception
     */
    public function creating(Project $project): void
    {
        // Ensure user has a plan
        if (! $project->user || ! $project->user->plan) {
            throw new Exception('Cannot create a project: user has no plan assigned.');
        }

        // Assign RAM/storage from user's plan
        $project->ram_allocated ??= $project->user->plan->ram;
        $project->storage_allocated ??= $project->user->plan->storage;

        // Ensure default status
        $project->status ??= ProjectStatus::Pending->value;
    }

    /**
     * Handle the Project "created" event.
     */
    public function created(Project $project): void
    {
        // Automatically assign the creator as project owner
        ProjectMember::create([
            'project_id' => $project->id,
            'user_id' => $project->user_id,
            'role' => ProjectMemberRole::Owner,
        ]);
    }

    /**
     * Handle the Project "updated" event.
     */
    public function updated(Project $project): void
    {
        //
    }

    /**
     * Handle the Project "deleted" event.
     */
    public function deleted(Project $project): void
    {
        //
    }

    /**
     * Handle the Project "restored" event.
     */
    public function restored(Project $project): void
    {
        //
    }

    /**
     * Handle the Project "force deleted" event.
     */
    public function forceDeleted(Project $project): void
    {
        //
    }
}
