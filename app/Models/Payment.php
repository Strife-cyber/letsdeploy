<?php

namespace App\Models;

use App\Enums\PaymentMethod;
use App\Enums\PaymentStatus;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;

/**
 * @property PaymentStatus $status
 * @property mixed $period_start
 * @property mixed $period_end
 * @property mixed $user_id
 * @property Project $project
 */
class Payment extends Model
{
    use HasFactory;

    protected $fillable = [
        'project_id',
        'user_id',
        'amount',
        'period_start',
        'period_end',
        'payment_method',
        'transaction_id',
        'proof_of_payment',
        'status',
        'validated_by',
        'notes',
    ];

    protected $casts = [
        'amount' => 'decimal:2',
        'period_start' => 'datetime',
        'period_end' => 'datetime',
        'payment_method' => PaymentMethod::class,
        'status' => PaymentStatus::class,
    ];

    /* ============================
        Relationships
    ============================ */

    public function project(): BelongsTo
    {
        return $this->belongsTo(Project::class);
    }

    public function user(): BelongsTo
    {
        return $this->belongsTo(User::class);
    }

    public function validator(): BelongsTo
    {
        return $this->belongsTo(User::class, 'validated_by');
    }

    /* ============================
        Helpers (Business Logic)
    ============================ */

    public function isPending(): bool
    {
        return $this->status === PaymentStatus::Pending;
    }

    public function isValidated(): bool
    {
        return $this->status === PaymentStatus::Validated;
    }

    public function isRejected(): bool
    {
        return $this->status === PaymentStatus::Rejected;
    }

    public function isActive(): bool
    {
        return $this->isValidated()
            && now()->between($this->period_start, $this->period_end);
    }
}
