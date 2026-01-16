<?php

namespace App\Enums;

enum DatabaseType: string
{
    case MySQL = 'mysql';
    case PostgreSQL = 'postgresql';
}
