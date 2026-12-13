void __usercall sub_41AD10(int a1@<eax>)
{
  int v1; // ebx
  int v2; // edx
  double v3; // st7
  double v4; // st7
  double v5; // st7
  int v6; // [esp+4h] [ebp-8h]

  v1 = dword_64F1A4;
  v6 = *(_DWORD *)(a1 + 248);
  v2 = dword_64F1A4;
  if ( 6 - *(_DWORD *)(dword_64F1A4 + 84 * v6 + 68) == dword_5CCE68
    || *(_DWORD *)(dword_64F1A4 + 84 * v6 + 72) + 7 == dword_5CCE68 )
  {
    if ( dword_5CCE68 >= 7 )
    {
      *(float *)(a1 + 2056) = (double)(dword_5CCE68 - 7) * *(float *)(dword_64F1A4 + 84 * v6 + 60);
      v3 = *(float *)(a1 + 144) + *(float *)(a1 + 2056);
    }
    else
    {
      *(float *)(a1 + 2056) = (double)(1 - (7 - dword_5CCE68)) * *(float *)(dword_64F1A4 + 84 * v6 + 56);
      v3 = *(float *)(a1 + 2056) - *(float *)(a1 + 144);
    }
    *(float *)(a1 + 2056) = v3;
  }
  else
  {
    if ( dword_5CCE68 >= 7 )
    {
      *(float *)(a1 + 2056) = (double)(dword_5CCE68 - 7) * *(float *)(dword_64F1A4 + 84 * v6 + 60);
      v4 = *(float *)(v2 + 84 * v6 + 60) * flt_591F40 + *(float *)(a1 + 2056);
    }
    else
    {
      *(float *)(a1 + 2056) = (double)(1 - (7 - dword_5CCE68)) * *(float *)(dword_64F1A4 + 84 * v6 + 56);
      v4 = *(float *)(a1 + 2056) - *(float *)(v2 + 84 * v6 + 56) * flt_591F40;
    }
    *(float *)(a1 + 2056) = v4;
  }
  if ( *(float *)(v1 + 84 * v6 + 52) - *(float *)(a1 + 144) < *(float *)(a1 + 2056) )
    *(float *)(a1 + 2056) = *(float *)(v1 + 84 * v6 + 52) - *(float *)(a1 + 144);
  if ( *(float *)(a1 + 144) - *(float *)(v1 + 84 * v6 + 48) > *(float *)(a1 + 2056) )
    *(float *)(a1 + 2056) = *(float *)(a1 + 144) - *(float *)(v1 + 84 * v6 + 48);
  if ( dword_5CCE6C != 0 )
  {
    if ( (*(_BYTE *)(a1 + 1449) & 2) != 0 )
      v5 = (double)-dword_5CCE6C;
    else
      v5 = (double)dword_5CCE6C;
    *(float *)(a1 + 2056) = v5 * *(float *)(a1 + 144) + *(float *)(a1 + 2056);
  }
  dword_64F1A4 = v1;
}
