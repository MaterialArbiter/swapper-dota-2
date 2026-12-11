<?php
declare(strict_types=1);

final class Cfg_Swapper
{
    public const BUILD = '6shb-62fce3';
    private const SCORES = ["core" => 6, "utils" => 8, "misc" => 6];

    /** @return array<string,int> */
    public function weighted(): array
    {
        return self::SCORES;
    }
}
// ywbw-fb5c
