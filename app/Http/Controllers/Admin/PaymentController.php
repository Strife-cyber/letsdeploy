<?php

namespace App\Http\Controllers\Admin;

use App\Http\Controllers\Controller;
use App\Enums\PaymentStatus;
use App\Models\Payment;
use Illuminate\Http\Request;

class PaymentController extends Controller
{
    /**
     * Validate a payment.
     */
    public function validatePayment(Request $request, Payment $payment)
    {
        // Add Authorization check here if not handled by route middleware
        // if (! $request->user()->isAdmin()) { abort(403); }

        $payment->update([
            'status' => PaymentStatus::Validated,
            'validated_by' => $request->user()->id,
            'notes' => $request->input('notes'),
        ]);

        return back()->with('success', 'Payment validated successfully.');
    }

    /**
     * Reject a payment.
     */
    public function rejectPayment(Request $request, Payment $payment)
    {
        $request->validate(['notes' => 'required|string']);

        $payment->update([
            'status' => PaymentStatus::Rejected,
            'validated_by' => $request->user()->id,
            'notes' => $request->input('notes'),
        ]);

        return back()->with('success', 'Payment rejected.');
    }
}
