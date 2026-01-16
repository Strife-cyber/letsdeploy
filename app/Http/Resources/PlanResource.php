<?php

namespace App\Http\Resources;

use Illuminate\Http\Request;
use Illuminate\Http\Resources\Json\JsonResource;

class PlanResource extends JsonResource
{
    /**
     * Transform the resource into an array.
     *
     * @return array<string, mixed>
     */
    public function toArray(Request $request): array
    {
        return [
            'id' => $this->id,
            'name' => $this->name,
            'price' => $this->price,
            'project_limit' => $this->project_limit,
            'storage_limit' => $this->storage_limit,
            'ram_limit' => $this->ram_limit,
            'description' => $this->description,
        ];
    }
}
