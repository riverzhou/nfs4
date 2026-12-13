int __usercall sub_548540@<eax>(char *a1@<eax>, int a2@<edx>)
{
  int v4; // esi
  int v5; // edx
  int v6; // ecx
  int v7; // edx
  int v8; // edx
  int v9; // ecx
  _DWORD *v10; // eax
  int v11; // edx
  int v12; // ecx
  int v14; // edx
  int v15; // [esp+0h] [ebp-20h] BYREF
  _DWORD v16[6]; // [esp+8h] [ebp-18h] BYREF

  sub_564690(&v15, v16);
  v4 = 0;
  if ( sub_54D640(v6, v5) != 0 && (v7 = v15, v15 != 0) )
  {
    sub_564700();
    sub_5646F0();
    sub_564690(v9, v8);
    v10 = sub_545990(a1, v15, a2);
    v4 = (int)v10;
    if ( v10 != nullptr )
    {
      plib_free_(v12, v10);
      dword_5C399C = v15;
    }
    plib_malloc_(v12, v11, v15);
    nullsub_5();
    if ( dword_5C6214 == nullptr || v4 == 0 )
      return v4;
    v14 = dword_5C6214();
    if ( v14 == 0 )
      sub_545B30(v4);
    return v14;
  }
  else
  {
    if ( v16[0] == 0 )
      return v4;
    plib_malloc_(v16[0], v7, v15);
    return 0;
  }
}
