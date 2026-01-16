<?php

use Illuminate\Support\Facades\Route;
use Inertia\Inertia;
use Laravel\Fortify\Features;

Route::get('/', function () {
    return Inertia::render('Welcome', [
        'plans' => \App\Models\Plan::all(),
        'canLogin' => Route::has('login'),
        'canRegister' => Route::has('register'),
    ]);
})->name('home');

Route::middleware(['auth', 'verified'])->group(function () {
    Route::get('/dashboard', function () {
        return Inertia::render('Dashboard');
    })->name('dashboard');

    Route::resource('projects', \App\Http\Controllers\ProjectController::class);
    Route::get('/projects/{project}/logs', [\App\Http\Controllers\ProjectController::class, 'logs'])->name('projects.logs');

    Route::resource('payments', \App\Http\Controllers\PaymentController::class)->only(['index', 'create', 'store', 'show']);
    Route::resource('plans', \App\Http\Controllers\PlanController::class)->only(['index']);

    // Admin Routes
    Route::prefix('admin')->name('admin.')->group(function () {
        Route::post('/payments/{payment}/validate', [\App\Http\Controllers\Admin\PaymentController::class, 'validatePayment'])->name('payments.validate');
        Route::post('/payments/{payment}/reject', [\App\Http\Controllers\Admin\PaymentController::class, 'rejectPayment'])->name('payments.reject');
    });
});

require __DIR__.'/settings.php';
