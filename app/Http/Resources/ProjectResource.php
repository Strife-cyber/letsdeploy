<?php

namespace App\Http\Resources;

use Illuminate\Http\Request;
use Illuminate\Http\Resources\Json\JsonResource;

class ProjectResource extends JsonResource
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
            'title' => $this->name, // Alias for UI if needed
            'type' => $this->type,
            'stack' => $this->stack,
            'subdomain' => $this->subdomain,
            'ram_allocated' => $this->ram_allocated,
            'storage_allocated' => $this->storage_allocated,
            'status' => $this->status,
            'repository' => [
                'url' => $this->repository?->url,
                'branch' => $this->repository?->branch,
                'provider' => $this->repository?->provider,
            ],
            'database' => [
                'type' => $this->database_type,
                'name' => $this->database_name,
                'user' => $this->database_user,
            ],
            'created_at' => $this->created_at->toIso8601String(),
            'updated_at' => $this->updated_at->toIso8601String(),
        ];
    }
}
