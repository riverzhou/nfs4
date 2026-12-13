int __usercall sub_40FB90@<eax>(int result@<eax>)
{
  int v1; // edx
  float v2; // [esp+0h] [ebp-Ch]
  int v3; // [esp+4h] [ebp-8h]
  float v4; // [esp+8h] [ebp-4h]

  v3 = result;
  if ( *(_WORD *)(result + 420) == 0 )
  {
    if ( *(int *)(result + 68) < 1050253722 )
      return sub_4F39C0();
    if ( *(_BYTE *)(result + 1135) != 0 )
    {
      sub_40E340(result);
      return sub_40D2E0(v3);
    }
    sub_40FE70(0.2);
    sub_40D2E0(v3);
    sub_40D080(v3);
    sub_40DFA0((float *)v3);
    v2 = sub_40D650((_DWORD *)v3);
    if ( *(_DWORD *)(v3 + 2100) == 1 || *(float *)(v3 + 1084) < 0.0 )
    {
      sub_40EBA0(v3);
    }
    else if ( (*(_BYTE *)(v3 + 505) & 2) != 0
           || (v1 = 84 * *(_DWORD *)(v3 + 248) + dword_64F1A4,
               -((double)*(int *)(v1 + 68) * *(float *)(v1 + 56)) <= *(float *)(v3 + 2072))
           && (double)*(int *)(v1 + 72) * *(float *)(v1 + 60) >= *(float *)(v3 + 2072)
           && v2 * flt_591778 >= fabs(flt_5CCB30)
           && dword_853B5C >= *(_DWORD *)(v3 + 1512)
           && (*(float *)(v3 + 412) <= dbl_591780
            || (v4 = *(float *)(v3 + 1084) * flt_591788, fabs(*(float *)(v3 + 1076)) <= v4)) )
    {
      if ( *(float *)(v3 + 2084) < dbl_591790 )
      {
        sub_40EBA0(v3);
        return sub_40E0A0(v3);
      }
      sub_40E610(v3);
    }
    else if ( dword_853B5C >= *(_DWORD *)(v3 + 1512) )
    {
      sub_40EE90(v3);
    }
    else
    {
      sub_40F570(v3);
    }
    return sub_40E0A0(v3);
  }
  return result;
}
