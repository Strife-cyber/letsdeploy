<?php

namespace App\Http\Controllers;

use App\Models\Payment;
use App\Http\Requests\StorePaymentRequest;
use App\Http\Requests\UpdatePaymentRequest;

class PaymentController extends Controller
{
    /**
     * Display a listing of the resource.
     */
    public function index()
    {
        $payments = request()->user()->payments()
            ->with(['project'])
            ->latest()
            ->paginate(10);

        return \Inertia\Inertia::render('Payments/Index', [
            'payments' => \App\Http\Resources\PaymentResource::collection($payments),
        ]);
    }

    /**
     * Show the form for creating a new resource.
     */
    public function create()
    {
        // Projects no longer needed as we pay for the user plan
        // $projects = request()->user()->projects()->select('projects.id', 'projects.name')->get();
        // Passing user plan details for context
        $plan = request()->user()->plan;

        return \Inertia\Inertia::render('Payments/Create', [
            'plan' => $plan,
        ]);
    }

    /**
     * Store a newly created resource in storage.
     */
    public function store(StorePaymentRequest $request)
    {
        $validated = $request->validated();
        $user = $request->user();

        // Handle File Upload
        $path = $request->file('proof_of_payment')->store('payments', 'private'); // Store in private disk

        // Create Payment
        \App\Models\Payment::create([
            'user_id' => $user->id,
            'project_id' => null, // Payment is for the Account/Plan now
            'amount' => $validated['amount'],
            'payment_method' => $validated['payment_method'],
            'transaction_id' => $validated['transaction_id'],
            'proof_of_payment' => $path,
            'status' => \App\Enums\PaymentStatus::Pending,
            // Logic for period could be dynamic based on Plan, hardcoded for 1 month now
            'period_start' => now(),
            'period_end' => now()->addMonth(),
        ]);

        return redirect()->route('payments.index')->with('success', 'Payment submitted successfully. Pending validation.');
    }

    /**
     * Display the specified resource.
     */
    public function show(Payment $payment)
    {
        if ($payment->user_id !== request()->user()->id) {
            abort(403);
        }

        return \Inertia\Inertia::render('Payments/Show', [
            'payment' => new \App\Http\Resources\PaymentResource($payment->load('project')),
        ]);
    }

    /**
     * Show the form for editing the specified resource.
     */
    public function edit(Payment $payment)
    {
        //
    }

    /**
     * Update the specified resource in storage.
     */
    public function update(UpdatePaymentRequest $request, Payment $payment)
    {
        //
    }

    /**
     * Remove the specified resource from storage.
     */
    public function destroy(Payment $payment)
    {
        //
    }
}
