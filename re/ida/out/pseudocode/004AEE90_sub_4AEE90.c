int __usercall sub_4AEE90@<eax>(int a1@<eax>)
{
  int v1; // ecx
  int v2; // ecx
  int v5; // [esp+8h] [ebp-18h]
  __int16 v6; // [esp+10h] [ebp-10h]
  int i; // [esp+14h] [ebp-Ch]
  __int16 v8; // [esp+1Ch] [ebp-4h]

  v5 = sub_47F320(a1);
  if ( stricmp_(v1, aTracks_1) == 0 || stricmp_(v2, aRectrk_0) == 0 )
    v6 = 35;
  else
    v6 = 15;
  if ( *(_WORD *)(a1 + 100) != 0 && v5 != 0 )
  {
    *(_WORD *)(a1 + 42) = 40;
    for ( i = 0; *(_WORD *)(v5 + 2 * i) != 0; ++i )
    {
      sub_530080(v2);
      v8 = sub_49F240();
      LOWORD(v2) = *(_WORD *)(a1 + 42);
      if ( v8 > (__int16)v2 )
        *(_WORD *)(a1 + 42) = v8;
    }
    if ( (*(_BYTE *)(a1 + 11) & 8) != 0 )
      *(_WORD *)(a1 + 42) += sub_49F240() + 10;
    *(_WORD *)(a1 + 42) += v6 + 5;
    *(_WORD *)(a1 + 44) = 16 * *(_WORD *)(a1 + 122) + 14;
    *(_WORD *)(a1 + 40) = *(_WORD *)(a1 + 12) - *(_WORD *)(a1 + 42);
    *(_WORD *)(a1 + 38) = *(_WORD *)(a1 + 14) + 16;
    return 0;
  }
  else
  {
    sub_4AD630();
    return 0;
  }
}
