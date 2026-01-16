<?php

namespace App\Models;

use App\Enums\DatabaseType;
use App\Enums\ProjectStack;
use App\Enums\ProjectStatus;
use App\Enums\ProjectType;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;

/**
 * @property mixed $id
 * @property user $user_id
 * @property User $user
 */
class Project extends Model
{
    /**
     * The attributes that are mass assignable.
     *
     * @var list<string>
     */
    protected $fillable = [
        'name',
        'type',
        'stack',
        'subdomain',
        'ram_allocated',
        'storage_allocated',
        'status',
        'user_id',
        'plan_id',
        'database_name',
        'database_user',
        'database_password',
        'database_type',
    ];

    protected $casts = [
        'type' => ProjectType::class,
        'stack' => ProjectStack::class,
        'status' => ProjectStatus::class,
        'database_type' => DatabaseType::class,
    ];

    public function user(): BelongsTo
    {
        return $this->belongsTo(User::class);
    }

    public function plan(): BelongsTo
    {
        return $this->belongsTo(Plan::class);
    }

    public function members(): BelongsToMany
    {
        return $this->belongsToMany(User::class, 'project_members')
            ->using(ProjectMember::class)
            ->withPivot('role')
            ->withTimestamps();
    }

    public function repository(): \Illuminate\Database\Eloquent\Relations\HasOne
    {
        return $this->hasOne(Repository::class);
    }
}
