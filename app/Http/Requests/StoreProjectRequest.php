<?php

namespace App\Http\Requests;

use Illuminate\Foundation\Http\FormRequest;

class StoreProjectRequest extends FormRequest
{
    /**
     * Determine if the user is authorized to make this request.
     */
    public function authorize(): bool
    {
        return true;
    }

    /**
     * Get the validation rules that apply to the request.
     *
     * @return array<string, \Illuminate\Contracts\Validation\ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'name' => ['required', 'string', 'max:255', 'unique:projects,name'],
            'type' => ['required', \Illuminate\Validation\Rule::enum(\App\Enums\ProjectType::class)],
            'stack' => ['required', \Illuminate\Validation\Rule::enum(\App\Enums\ProjectStack::class)],
            'repository_url' => ['required', 'url'],
            'branch' => ['nullable', 'string', 'max:255'],
            'database_type' => ['nullable', \Illuminate\Validation\Rule::enum(\App\Enums\DatabaseType::class)],
        ];
    }
}
