int __usercall sub_418740@<eax>(int a1@<eax>)
{
  double v1; // st7
  int v4; // [esp+8h] [ebp-4h]

  sub_444880();
  v4 = *(_DWORD *)(a1 + 248);
  if ( dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) == 0) && dword_5ACEB0 == 1
    || dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) != 0) && dword_5ACEB0 == -1 )
  {
    v1 = (double)*(int *)(dword_64F1A4 + 84 * v4 + 72) * *(float *)(dword_64F1A4 + 84 * v4 + 60)
       - *(float *)(dword_64F1A4 + 84 * v4 + 60) * dbl_591E78;
  }
  else
  {
    v1 = (double)*(int *)(dword_64F1A4 + 84 * v4 + 68) * -*(float *)(dword_64F1A4 + 84 * v4 + 56)
       + *(float *)(dword_64F1A4 + 84 * v4 + 56) * dbl_591E78;
  }
  *(float *)(a1 + 2056) = v1;
  dword_689DBC = dword_5B2C48 * dword_5B2C44;
  dword_5B2C44 = (unsigned __int16)(dword_5B2C48 * dword_5B2C44);
  *(float *)(a1 + 1504) = flt_5ACE90[(4 * ((dword_689DBC & 0xFFFF00u) >> 8)) >> 16];
  *(float *)(a1 + 2056) = *(float *)(a1 + 1504) + *(float *)(a1 + 2056);
  sub_418630(a1);
  *(float *)(a1 + 2080) = *(float *)(a1 + 2052);
  *(float *)(a1 + 2084) = fabs(*(float *)(a1 + 2080));
  return sub_419780();
}
