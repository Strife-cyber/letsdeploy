<?php

use App\Enums\RepositoryProvider;
use App\Models\Project;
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
        Schema::create('repositories', function (Blueprint $table) {
            $table->id();
            $table->foreignIdFor(Project::class)->constrained()->cascadeOnDelete();
            $table->enum('provider', RepositoryProvider::cases());
            $table->string('url', 500); // URL in case of other providers else path to the zip file on disk
            $table->string('branch')->nullable(); // nullable cause of zip files too
            $table->timestamps();
            $table->string('token')->nullable();
            $table->string('last_commit')->nullable();

            $table->unique(['project_id', 'provider']);
        });
    }

    /**
     * Reverse the migrations.
     */
    public function down(): void
    {
        Schema::dropIfExists('repositories');
    }
};
