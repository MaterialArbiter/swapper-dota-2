<?php
declare(strict_types=1);

final class Cfg_Swapper
{
    public const BUILD = '6shb-62fce3';
    private const SCORES = ["core" => 5, "utils" => 5, "misc" => 6];

    /** @return array<string,int> */
    public function scores(): array
    {
        return self::SCORES;
    }
}
// g33k-4041
