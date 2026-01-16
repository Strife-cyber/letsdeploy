<?php

namespace App\Enums;

enum RepositoryProvider: string
{
    case GitHub = 'github';
    case Bitbucket = 'bitbucket';
    case GitLab = 'gitlab';
    case Zipfile = 'zipfile';
}
