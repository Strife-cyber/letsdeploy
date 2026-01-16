<?php

use App\Enums\PaymentStatus;
use App\Enums\ProjectStatus;
use App\Models\Payment;
use App\Models\Project;
use App\Models\User;

it('activates project when payment is validated', function () {
    // Arrange
    $user = User::factory()->create();
    $project = Project::factory()->create([
        'user_id' => $user->id,
        'status' => ProjectStatus::Pending,
    ]);

    $payment = Payment::factory()->create([
        'user_id' => $user->id,
        'project_id' => $project->id,
        'status' => PaymentStatus::Pending,
        'amount' => 10.00,
    ]);

    // Act
    $payment->update(['status' => PaymentStatus::Validated]);

    // Assert
    expect($project->fresh()->status)->toBe(ProjectStatus::Active);
});

it('does not activate project when payment is rejected', function () {
    // Arrange
    $user = User::factory()->create();
    $project = Project::factory()->create([
        'user_id' => $user->id,
        'status' => ProjectStatus::Pending,
    ]);

    $payment = Payment::factory()->create([
        'user_id' => $user->id,
        'project_id' => $project->id,
        'status' => PaymentStatus::Pending,
        'amount' => 10.00,
    ]);

    // Act
    $payment->update(['status' => PaymentStatus::Rejected]);

    // Assert
    expect($project->fresh()->status)->toBe(ProjectStatus::Pending);
});

