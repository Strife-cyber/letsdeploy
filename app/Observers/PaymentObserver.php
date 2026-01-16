<?php

namespace App\Observers;

use App\Models\Payment;

class PaymentObserver
{
    /**
     * Handle the Payment "created" event.
     */
    public function created(Payment $payment): void
    {
        // TODO: Send "Payment Received" notification
    }

    /**
     * Handle the Payment "updated" event.
     */
    public function updated(Payment $payment): void
    {
        if ($payment->isValidated() && $payment->wasChanged('status')) {
            $project = $payment->project;

            if ($project && $project->status !== \App\Enums\ProjectStatus::Active) {
                $project->update(['status' => \App\Enums\ProjectStatus::Active]);
            }

            // TODO: Send "Payment Validated" notification
        }

        if ($payment->isRejected() && $payment->wasChanged('status')) {
            // TODO: Send "Payment Rejected" notification
        }
    }

    /**
     * Handle the Payment "deleted" event.
     */
    public function deleted(Payment $payment): void
    {
        //
    }

    /**
     * Handle the Payment "restored" event.
     */
    public function restored(Payment $payment): void
    {
        //
    }

    /**
     * Handle the Payment "force deleted" event.
     */
    public function forceDeleted(Payment $payment): void
    {
        //
    }
}
