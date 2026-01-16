<?php

namespace App\Policies;

use App\Enums\ProjectMemberRole;
use App\Enums\UserRole;
use App\Models\Repository;
use App\Models\User;

class RepositoryPolicy
{
    /**
     * Determine whether the user can view any models.
     */
    public function viewAny(User $user): bool
    {
        return false;
    }

    /**
     * Determine whether the user can view the model.
     */
    public function view(User $user, Repository $repository): bool
    {
        // Admins can view all
        if ($user->role === UserRole::ADMIN) {
            return true;
        }

        // Only project members can view
        return $repository->project
            ->members()
            ->where('user_id', $user->id)
            ->exists();
    }

    /**
     * Determine whether the user can create models.
     */
    public function create(User $user): bool
    {
        return false;
    }

    /**
     * Determine whether the user can update the model.
     */
    public function update(User $user, Repository $repository): bool
    {
        // Admins can do anything
        if ($user->role === UserRole::ADMIN) {
            return true;
        }

        // Only Owners of the project can update
        return $repository->project
            ->members()
            ->where('user_id', $user->id)
            ->whereIn('role', [ProjectMemberRole::Owner, ProjectMemberRole::Editor])
            ->exists();
    }

    /**
     * Determine whether the user can delete the model.
     */
    public function delete(User $user, Repository $repository): bool
    {
        // Only the owner can delete the project
        return $repository->project
            ->members()
            ->where('user_id', $user->id)
            ->where('role', ProjectMemberRole::Owner)
            ->exists();
    }

    /**
     * Determine whether the user can restore the model.
     */
    public function restore(User $user, Repository $repository): bool
    {
        return false;
    }

    /**
     * Determine whether the user can permanently delete the model.
     */
    public function forceDelete(User $user, Repository $repository): bool
    {
        return false;
    }
}
