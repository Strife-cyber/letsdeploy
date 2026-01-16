<?php

namespace Database\Seeders;

use App\Enums\PlanType;
use App\Models\Plan;
use Illuminate\Database\Seeder;

class PlanSeeder extends Seeder
{
    /**
     * Run the database seeds.
     */
    public function run(): void
    {
        Plan::insert([
            [
                'name' => PlanType::Basic->value,
                'ram' => 0.5,
                'storage' => 1,
                'projects' => 1,
                'price' => 1500,
            ],
            [
                'name' => PlanType::Standard->value,
                'ram' => 0.8,
                'storage' => 5,
                'projects' => 3,
                'price' => 2500,
            ],
            [
                'name' => PlanType::Advanced->value,
                'ram' => 1,
                'storage' => 20,
                'projects' => 5,
                'price' => 5000,
            ],
        ]);
    }
}
