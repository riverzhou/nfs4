char *__usercall sub_4AA090@<eax>(unsigned int *a1@<eax>)
{
  unsigned int v1; // eax

  v1 = *a1;
  if ( v1 < 8 )
  {
    if ( v1 == 6 )
      return (char *)a1[24];
    else
      return nullptr;
  }
  else if ( v1 <= 8 )
  {
    return (char *)a1[44];
  }
  else if ( v1 == 12 && (sub_492550(), stricmp_() == 0) )
  {
    return aCrCirc;
  }
  else
  {
    return nullptr;
  }
}
