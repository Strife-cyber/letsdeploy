<?php

namespace App\Providers;

use App\Models\Payment;
use App\Models\Project;
use App\Models\Repository;
use App\Observers\PaymentObserver;
use App\Observers\ProjectObserver;
use App\Policies\PaymentPolicy;
use App\Policies\ProjectPolicy;
use App\Policies\RepositoryPolicy;
use Carbon\CarbonImmutable;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;
use Illuminate\Validation\Rules\Password;

class AppServiceProvider extends ServiceProvider
{
    /**
     * Register any application services.
     */
    public function register(): void
    {
        //
    }

    /**
     * Bootstrap any application services.
     */
    public function boot(): void
    {
        // Register observers first
        Project::observe(ProjectObserver::class);
        Payment::observe(PaymentObserver::class);

        // Register policies
        Gate::policy(Project::class, ProjectPolicy::class);
        Gate::policy(Repository::class, RepositoryPolicy::class);
        Gate::policy(Payment::class, PaymentPolicy::class);

        $this->configureDefaults();
    }

    protected function configureDefaults(): void
    {
        Date::use(CarbonImmutable::class);

        DB::prohibitDestructiveCommands(
            app()->isProduction(),
        );

        Password::defaults(fn (): ?Password => app()->isProduction()
            ? Password::min(12)
                ->mixedCase()
                ->letters()
                ->numbers()
                ->symbols()
                ->uncompromised()
            : null
        );
    }
}
