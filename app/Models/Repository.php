<?php

namespace App\Models;

use App\Enums\RepositoryProvider;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/**
 * @property Project $project
 */
class Repository extends Model
{
    protected $fillable = [
        'project_id',
        'provider',
        'url',
        'branch',
        'token',
        'last_commit',
    ];

    protected $casts = [
        'provider' => RepositoryProvider::class,
    ];

    public function project(): BelongsTo
    {
        return $this->belongsTo(Project::class);
    }
}
