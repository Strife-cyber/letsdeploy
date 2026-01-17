<?php

namespace App\Jobs;

use App\Models\Project;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Support\Facades\Log;

class DeployProject implements ShouldQueue
{
    use Queueable;

    /**
     * Create a new job instance.
     */
    public function __construct(public Project $project)
    {
        //
    }

    /**
     * Execute the job.
     */
    public function handle(): void
    {
        // Placeholder for deployment logic - Simply mark as Active for now
        Log::info("Deploying project: {$this->project->name} (ID: {$this->project->id})");
        
        // Simulate delay if needed, or just update immediately
        $this->project->update([
            'status' => \App\Enums\ProjectStatus::Active,
        ]);
    }
}
