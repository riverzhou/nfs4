int sub_551720()
{
  int result; // eax
  int v1; // esi
  int v2; // edx
  int v3; // ecx
  int v4; // [esp+0h] [ebp-18h] BYREF
  char v5[4]; // [esp+4h] [ebp-14h] BYREF
  int v6[4]; // [esp+8h] [ebp-10h] BYREF

  result = sub_54D7C0(&v4, v6, v5);
  if ( result != 0 )
  {
    v1 = sub_54D960();
    plib_malloc_(v3, v2, v4);
    return v1;
  }
  return result;
}
