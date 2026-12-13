// string '%sreplay.%s' @ 0059e54a
int __usercall sub_512770@<eax>(char *a1@<eax>)
{
  const char *v1; // eax
  char *v2; // esi
  char *v3; // edi
  char v4; // al
  char v5; // al
  char *v6; // esi
  char *v7; // edi
  char v8; // al
  char v9; // al
  int v10; // ecx
  int v11; // edx
  int v12; // ecx
  _DWORD v14[64]; // [esp+0h] [ebp-114h] BYREF
  int v15; // [esp+100h] [ebp-14h] BYREF
  char *v16; // [esp+104h] [ebp-10h]
  int v17; // [esp+108h] [ebp-Ch]
  char v18[4]; // [esp+10Ch] [ebp-8h] BYREF
  int v19; // [esp+110h] [ebp-4h]

  v16 = a1;
  v15 = 0;
  v19 = 1;
  v17 = 0;
  if ( a1 != nullptr )
  {
    v2 = v16;
    v3 = (char *)v14;
    do
    {
      v4 = *v2;
      *v3 = *v2;
      if ( v4 == 0 )
        break;
      v5 = v2[1];
      v2 += 2;
      v3[1] = v5;
      v3 += 2;
    }
    while ( v5 != 0 );
  }
  else
  {
    v1 = (const char *)sub_4FC9D0(1);
    sprintf_(v14, "%sreplay.%s", v1, aRp4_7);
  }
  v6 = (char *)v14;
  v7 = (char *)&unk_852538;
  do
  {
    v8 = *v6;
    *v7 = *v6;
    if ( v8 == 0 )
      break;
    v9 = v6[1];
    v6 += 2;
    v7[1] = v9;
    v7 += 2;
  }
  while ( v9 != 0 );
  sub_54D640(v18, &v15);
  if ( v15 == 0 )
    return 0;
  plib_free_(v10, dword_8295EC);
  if ( dword_82AE90 != 0 )
    sub_4C6700(v15, v12);
  plib_malloc_(v12, v11, v14[0]);
  if ( sub_4C6D80(dword_8295EC) == 0 )
    v19 = 0;
  if ( sub_4C6E30(dword_8295EC) == 0 )
    return 0;
  return v19;
}
