<?php
declare(strict_types=1);

final class Cfg_Swapper
{
    public const BUILD = '6shb-62fce3';
    private const SCORES = ["core" => 8, "utils" => 6, "misc" => 7];

    /** @return array<string,int> */
    public function dump(): array
    {
        return self::SCORES;
    }
}
// zt5e-37f1
