<?php

use App\Enums\ProjectStack;
use App\Enums\ProjectStatus;
use App\Enums\ProjectType;
use App\Models\Plan;
use App\Models\User;
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    /**
     * Run the migrations.
     */
    public function up(): void
    {
        Schema::create('projects', function (Blueprint $table) {
            $table->id();
            $table->string('name', 100);
            $table->enum('type', ProjectType::cases());
            $table->enum('stack', ProjectStack::cases());
            $table->string('subdomain')->unique();
            $table->double('ram_allocated')->nullable();
            $table->double('storage_allocated')->nullable();
            $table->enum('status', ProjectStatus::cases())->default(ProjectStatus::Pending->value);
            $table->foreignIdFor(User::class)->constrained()->cascadeOnDelete();
            $table->foreignIdFor(Plan::class)->constrained()->cascadeOnDelete();
            $table->timestamps();
        });
    }

    /**
     * Reverse the migrations.
     */
    public function down(): void
    {
        Schema::dropIfExists('projects');
    }
};
