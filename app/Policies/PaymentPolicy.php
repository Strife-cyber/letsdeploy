<?php

namespace App\Policies;

use App\Models\Payment;
use App\Models\User;

class PaymentPolicy
{
    /**
     * Determine whether the user can view any models.
     */
    public function viewAny(User $user): bool
    {
        return $user->is_admin;
    }

    /**
     * Determine whether the user can view the model.
     */
    public function view(User $user, Payment $payment): bool
    {
        // Admin
        if ($user->is_admin) {
            return true;
        }

        // User who paid
        if ($payment->user_id === $user->id) {
            return true;
        }

        // Owner of the project
        return $payment->project->user_id === $user->id;
    }

    /**
     * Determine whether the user can create models.
     */
    public function create(User $user): bool
    {
        return true; // any authenticated user can submit payment proof
    }

    /**
     * Determine whether the user can update the model.
     * Update payment (FORBIDDEN)
     */
    public function update(User $user, Payment $payment): bool
    {
        return false;
    }

    /**
     * Determine whether the user can delete the model.
     * Delete payment (FORBIDDEN)
     */
    public function delete(User $user, Payment $payment): bool
    {
        return false;
    }

    /**
     * Determine whether the user can restore the model.
     */
    public function restore(User $user, Payment $payment): bool
    {
        return false;
    }

    /**
     * Determine whether the user can permanently delete the model.
     */
    public function forceDelete(User $user, Payment $payment): bool
    {
        return false;
    }

    /**
     * Approve payment (admin only)
     */
    public function approve(User $user, Payment $payment): bool
    {
        return $user->is_admin && $payment->isPending();
    }

    /**
     * Reject payment (admin only)
     */
    public function reject(User $user, Payment $payment): bool
    {
        return $user->is_admin && $payment->isPending();
    }
}
